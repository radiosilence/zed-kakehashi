//! The Zed extension for kakehashi, a language server for code embedded in
//! other files. It finds or downloads the binary, installs the parsers of the files it is
//! attached to, and configures it: what counts as embedded code is in `config/`,
//! which the user's own configuration adds to and overrides.

use std::fs;
use std::path::{Path, PathBuf};

use zed_extension_api::serde_json::Value;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{
    self as zed, Architecture, Command, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus, Os, Worktree,
};

/// The server's name in `extension.toml`, in the user's `lsp` settings and on
/// `PATH`.
const SERVER: &str = "kakehashi";

/// Where kakehashi's releases are, for when `PATH` has none.
const REPOSITORY: &str = "atusy/kakehashi";

/// The language servers for embedded shell, best first, each with the file in
/// `config/` that starts it. The first on `PATH` is used.
const SHELL_SERVERS: [(&str, &str); 2] = [
    ("bash-ls-rs", "bash-ls-rs.toml"),
    ("bash-language-server", "bash-language-server.toml"),
];

/// The variable that says where kakehashi keeps parsers and their queries.
const DATA_DIR: &str = "KAKEHASHI_DATA_DIR";

/// The variable that names the program a shell server runs as shellcheck.
const SHELLCHECK_PATH: &str = "SHELLCHECK_PATH";

/// The variable that holds shellcheck's arguments, and its default. The findings
/// left out are about values and variables that the rest of the file supplies or
/// uses, the `${{ }}` of a GitHub workflow, the `-` of a YAML `|-` block, and the
/// backticks around a JavaScript template.
///
/// Both shell servers read the environment, but bash-language-server ignores it
/// once kakehashi's configuration has `settings` for it.
const SHELLCHECK_ARGUMENTS: (&str, &str) = (
    "SHELLCHECK_ARGUMENTS",
    "--exclude=SC1083,SC1091,SC2006,SC2034,SC2043,SC2050,SC2092,SC2153,SC2154,SC2157,SC2193,SC2194,SC2215,SC2296",
);

macro_rules! shipped {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("../config/", $path)))),*]
    };
}

/// The files in `config/`. They are written to the extension's work directory for
/// kakehashi to read, and name each other by relative paths.
const CONFIG: &[(&str, &str)] = shipped![
    "bash-language-server.toml",
    "bash-ls-rs.toml",
    "host/dockerfile.scm",
    "host/ecma.scm",
    "host/go.scm",
    "host/highlights.scm",
    "host/json.scm",
    "host/markdown.scm",
    "host/python.scm",
    "host/toml.scm",
    "host/yaml.scm",
    "kakehashi.toml",
    "queries/bash/injections.scm",
    "shellcheck.cjs",
    "template/heredocs.scm",
    "template/pieces.scm",
    "template/whole.scm",
];

/// The parsers behind the `language_ids` in `extension.toml`, then those of
/// embedded languages for which `config/kakehashi.toml` turns `autoInstall` off.
/// kakehashi can install the parser of an embedded language itself, but not of a
/// language that its configuration names as a `base`, as it does for each host.
const PARSERS: [&str; 12] = [
    "bash",
    "dockerfile",
    "go",
    "javascript",
    "json",
    "markdown",
    "python",
    "toml",
    "tsx",
    "typescript",
    "yaml",
    "awk",
];

/// A variable's value, if it has one. Of two with one name, the later wins, as it
/// does for a process.
fn variable<'a>(env: &'a [(String, String)], name: &str) -> Option<&'a str> {
    env.iter()
        .rev()
        .find(|(key, value)| key == name && !value.is_empty())
        .map(|(_, value)| value.as_str())
}

/// The user's configuration file, which kakehashi skips if it does not exist.
fn user_config(env: &[(String, String)]) -> Option<String> {
    let config = match variable(env, "XDG_CONFIG_HOME") {
        Some(config) => config.to_owned(),
        None => format!("{}/.config", variable(env, "HOME")?),
    };
    Some(format!("{config}/kakehashi/kakehashi.toml"))
}

/// A path in the work directory as a program outside the extension has to be given
/// it. On Windows the work directory comes as `/C:/...`, which Zed corrects only in
/// the command that starts the server.
fn host_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    match path.strip_prefix('/') {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => rest.to_owned(),
        _ => path.into_owned(),
    }
}

/// The arguments that name kakehashi's configuration files, each overriding those
/// before it. Naming them stops kakehashi from also reading `kakehashi.toml` in
/// the project, which could name any program to run.
fn arguments(work_dir: &Path, shell_server: Option<&str>, env: &[(String, String)]) -> Vec<String> {
    let shipped = |name: &str| host_path(&work_dir.join("config").join(name));
    [
        Some(shipped("kakehashi.toml")),
        shell_server.map(shipped),
        user_config(env),
    ]
    .into_iter()
    .flatten()
    .flat_map(|file| ["--config-file".to_owned(), file])
    .collect()
}

/// Writes `config/` to the work directory, over what an earlier version left.
fn write_config(work_dir: &Path) -> zed::Result<()> {
    for (path, contents) in CONFIG {
        let path = work_dir.join("config").join(path);
        path.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, contents))
            .map_err(|error| format!("writing {}: {error}", path.display()))?;
    }
    Ok(())
}

/// The name of a release's archive for a platform. None is built for Windows on
/// Arm, which runs the other one.
fn archive(tag: &str, os: Os, architecture: Architecture) -> zed::Result<String> {
    let target = match (os, architecture) {
        (Os::Mac, Architecture::Aarch64) => "aarch64-apple-darwin.tar.gz",
        (Os::Mac, Architecture::X8664) => "x86_64-apple-darwin.tar.gz",
        (Os::Linux, Architecture::Aarch64) => "aarch64-unknown-linux-gnu.tar.gz",
        (Os::Linux, Architecture::X8664) => "x86_64-unknown-linux-gnu.tar.gz",
        (Os::Windows, Architecture::Aarch64 | Architecture::X8664) => "x86_64-pc-windows-msvc.zip",
        (_, Architecture::X86) => {
            return Err("kakehashi has no build for this computer; install it on PATH".into());
        }
    };
    Ok(format!("{SERVER}-{tag}-{target}"))
}

/// The directories in the work directory that a download made: one for each
/// release, and what is left of any that was cut short.
fn downloads(work_dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(work_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("kakehashi-"))
        })
}

/// Each downloaded kakehashi, whichever release it is of.
fn downloaded(work_dir: &Path, program: &str) -> Vec<PathBuf> {
    downloads(work_dir)
        .filter(|directory| directory.extension().is_none_or(|end| end != "partial"))
        .map(|directory| directory.join(program))
        .filter(|path| path.is_file())
        .collect()
}

/// Whether a downloaded kakehashi runs here, and why not. A Linux build may need a
/// newer C library than the system has.
fn runs(path: &Path) -> zed::Result<()> {
    let output = Command::new(host_path(path)).arg("--version").output();
    let problem = match output {
        Ok(output) if output.status == Some(0) => return Ok(()),
        Ok(output) => String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        Err(error) => error,
    };
    Err(format!(
        "the downloaded kakehashi does not run here, so install one on PATH: {problem}"
    ))
}

/// The latest release's kakehashi, downloaded if it is not there yet. It is
/// unpacked under another name first, so that a download cut short is not taken
/// for a whole one.
fn latest(server: &LanguageServerId, work_dir: &Path, program: &str) -> zed::Result<PathBuf> {
    let (os, architecture) = zed::current_platform();
    zed::set_language_server_installation_status(
        server,
        &LanguageServerInstallationStatus::CheckingForUpdate,
    );
    let release = zed::latest_github_release(
        REPOSITORY,
        GithubReleaseOptions {
            require_assets: true,
            pre_release: false,
        },
    )?;
    let tag = &release.version;
    let directory = work_dir.join(format!("{SERVER}-{tag}"));
    let path = directory.join(program);
    if path.is_file() {
        return Ok(path);
    }
    let name = archive(tag, os, architecture)?;
    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .ok_or_else(|| format!("kakehashi {tag} has no {name}"))?;
    zed::set_language_server_installation_status(
        server,
        &LanguageServerInstallationStatus::Downloading,
    );
    let partial = format!("{SERVER}-{tag}.partial");
    let _ = fs::remove_dir_all(work_dir.join(&partial));
    let file_type = match os {
        Os::Windows => DownloadedFileType::Zip,
        Os::Mac | Os::Linux => DownloadedFileType::GzipTar,
    };
    zed::download_file(&asset.download_url, &partial, file_type)
        .map_err(|error| format!("downloading {name}: {error}"))?;
    zed::make_file_executable(&format!("{partial}/{program}"))?;
    fs::rename(work_dir.join(&partial), &directory)
        .map_err(|error| format!("moving {partial}: {error}"))?;
    Ok(path)
}

/// kakehashi, looked for once each time Zed starts.
#[derive(Default)]
struct KakehashiExtension {
    downloaded: Option<PathBuf>,
}

impl KakehashiExtension {
    /// The latest release, or an earlier one downloaded before if that cannot be had
    /// or does not run. The earlier ones go once the latest is known to run.
    fn download(&mut self, server: &LanguageServerId, work_dir: &Path) -> zed::Result<String> {
        let program = match zed::current_platform().0 {
            Os::Windows => "kakehashi.exe",
            Os::Mac | Os::Linux => SERVER,
        };
        if let Some(path) = self.downloaded.as_ref().filter(|path| path.is_file()) {
            return Ok(host_path(path));
        }
        let found = latest(server, work_dir, program);
        let path = match found.and_then(|path| runs(&path).map(|()| path)) {
            Ok(path) => {
                for other in downloads(work_dir).filter(|other| !path.starts_with(other)) {
                    let _ = fs::remove_dir_all(other);
                }
                path
            }
            Err(error) => downloaded(work_dir, program)
                .into_iter()
                .find(|path| runs(path).is_ok())
                .ok_or(error)?,
        };
        let command = host_path(&path);
        self.downloaded = Some(path);
        Ok(command)
    }
}

impl zed::Extension for KakehashiExtension {
    fn new() -> Self {
        Self::default()
    }

    fn language_server_command(
        &mut self,
        server: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Command> {
        // Zed does not ask the extension for a command when the settings name a
        // path, so only arguments and environment can be set here.
        let (args, configured_env) = LspSettings::for_worktree(SERVER, worktree)
            .ok()
            .and_then(|settings| settings.binary)
            .map(|binary| (binary.arguments, binary.env))
            .unwrap_or_default();
        // The directory Zed gives the extension is its current one.
        let work_dir = std::env::current_dir()
            .map_err(|error| format!("reading the work directory: {error}"))?;
        let command = match worktree.which(SERVER) {
            Some(command) => command,
            None => self.download(server, &work_dir)?,
        };
        write_config(&work_dir)?;
        // The shell's environment, so that kakehashi finds the language servers
        // it starts, then the user's additions to it.
        let mut env = worktree.shell_env();
        env.extend(configured_env.into_iter().flatten());
        if variable(&env, DATA_DIR).is_none() {
            let data = host_path(&work_dir.join("data"));
            env.push((DATA_DIR.to_owned(), data));
        }
        // An empty SHELLCHECK_PATH turns shellcheck off, so one that is set stays.
        let is_set = |name| env.iter().any(|(key, _)| key == name);
        let (has_path, has_arguments) = (is_set(SHELLCHECK_PATH), is_set(SHELLCHECK_ARGUMENTS.0));
        if !has_arguments {
            let (name, arguments) = SHELLCHECK_ARGUMENTS;
            env.push((name.to_owned(), arguments.to_owned()));
        }
        // Windows does not run a script by its `#!` line. Without this one, an
        // indented heredoc is reported as an error.
        if !has_path
            && zed::current_platform().0 != zed::Os::Windows
            && worktree.which("node").is_some()
            && worktree.which("shellcheck").is_some()
        {
            let program = work_dir.join("config/shellcheck.cjs");
            let program = program.to_string_lossy().into_owned();
            zed::make_file_executable(&program)?;
            env.push((SHELLCHECK_PATH.to_owned(), program));
        }
        let shell_server = SHELL_SERVERS
            .iter()
            .find(|(program, _)| worktree.which(program).is_some())
            .map(|(_, config)| *config);
        let args = args.unwrap_or_else(|| arguments(&work_dir, shell_server, &env));
        // Installing a parser that is there already takes no time or network. One
        // that cannot be installed costs only its own language, so kakehashi starts
        // regardless, and logs which one it could not load.
        zed::set_language_server_installation_status(
            server,
            &LanguageServerInstallationStatus::Downloading,
        );
        for parser in PARSERS {
            let _ = Command::new(&command)
                .args(["language", "install", parser])
                .envs(env.clone())
                .output();
        }
        Ok(Command { command, args, env })
    }

    fn language_server_initialization_options(
        &mut self,
        _server: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Option<Value>> {
        Ok(LspSettings::for_worktree(SERVER, worktree)?.initialization_options)
    }
}

zed::register_extension!(KakehashiExtension);

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{
        Architecture, CONFIG, Os, PARSERS, SHELL_SERVERS, archive, arguments, downloaded, fs,
        host_path, user_config,
    };

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn shipped(name: &str) -> &'static str {
        CONFIG.iter().find(|(path, _)| *path == name).unwrap().1
    }

    /// The parsers behind the names in `extension.toml`'s `language_ids`.
    fn hosts() -> Vec<&'static str> {
        let mut hosts: Vec<_> = include_str!("../extension.toml")
            .lines()
            .filter_map(|line| line.strip_suffix("_host\"")?.rsplit('"').next())
            .collect();
        hosts.sort_unstable();
        hosts.dedup();
        hosts
    }

    #[test]
    fn user_config_follows_xdg_then_home() {
        let both = env(&[("HOME", "/home/a"), ("XDG_CONFIG_HOME", "/config")]);
        assert_eq!(
            user_config(&both).unwrap(),
            "/config/kakehashi/kakehashi.toml"
        );
        let empty = env(&[("HOME", "/home/a"), ("XDG_CONFIG_HOME", "")]);
        assert_eq!(
            user_config(&empty).unwrap(),
            "/home/a/.config/kakehashi/kakehashi.toml"
        );
        let overridden = env(&[("HOME", "/home/a"), ("HOME", "/home/b")]);
        assert_eq!(
            user_config(&overridden).unwrap(),
            "/home/b/.config/kakehashi/kakehashi.toml"
        );
        assert_eq!(user_config(&[]), None);
    }

    #[test]
    fn the_users_configuration_is_read_last() {
        let home = env(&[("HOME", "/home/a")]);
        assert_eq!(
            arguments(Path::new("/work"), Some("bash-ls-rs.toml"), &home),
            [
                "--config-file",
                "/work/config/kakehashi.toml",
                "--config-file",
                "/work/config/bash-ls-rs.toml",
                "--config-file",
                "/home/a/.config/kakehashi/kakehashi.toml",
            ]
        );
        assert_eq!(
            arguments(Path::new("/work"), None, &[]),
            ["--config-file", "/work/config/kakehashi.toml"]
        );
    }

    /// kakehashi runs every server it is given, so a configuration of the user's
    /// own has to replace the one that is shipped, whichever that is.
    #[test]
    fn every_shell_server_has_the_name_a_users_configuration_overrides() {
        for (program, config) in SHELL_SERVERS {
            let config = shipped(config);
            assert!(config.contains("\n[languageServers.bash-language-server]\n"));
            assert!(config.contains(&format!("cmd = [\"{program}\", \"start\"]\n")));
        }
    }

    #[test]
    fn every_platform_with_a_build_has_an_archive() {
        let name = |os, architecture| archive("v1.0.0", os, architecture).unwrap();
        assert_eq!(
            name(Os::Mac, Architecture::Aarch64),
            "kakehashi-v1.0.0-aarch64-apple-darwin.tar.gz"
        );
        assert_eq!(
            name(Os::Linux, Architecture::X8664),
            "kakehashi-v1.0.0-x86_64-unknown-linux-gnu.tar.gz"
        );
        assert_eq!(
            name(Os::Windows, Architecture::Aarch64),
            name(Os::Windows, Architecture::X8664)
        );
        assert!(archive("v1.0.0", Os::Linux, Architecture::X86).is_err());
    }

    #[test]
    fn a_windows_path_loses_the_slash_before_its_drive() {
        assert_eq!(host_path(Path::new("/C:/Users/a")), "C:/Users/a");
        assert_eq!(host_path(Path::new("/home/a")), "/home/a");
    }

    #[test]
    fn a_download_cut_short_is_not_used() {
        let root = std::env::temp_dir().join(format!("zed-kakehashi-{}", std::process::id()));
        let add = |directory: &str| {
            fs::create_dir_all(root.join(directory)).unwrap();
            fs::write(root.join(directory).join("kakehashi"), "").unwrap();
        };
        add("config");
        add("kakehashi-v1.1.0.partial");
        assert!(downloaded(&root, "kakehashi").is_empty());
        add("kakehashi-v1.0.0");
        let found = downloaded(&root, "kakehashi");
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(found, [root.join("kakehashi-v1.0.0/kakehashi")]);
    }

    #[test]
    fn every_host_is_configured_and_has_its_parser_installed() {
        let config = shipped("kakehashi.toml");
        for host in hosts() {
            assert!(PARSERS.contains(&host), "{host}'s parser is not installed");
            let entry = format!("[languages.{host}_host]\nbase = \"{host}\"\n");
            assert!(config.contains(&entry), "{host}_host is not configured");
        }
    }

    #[test]
    fn every_language_without_auto_install_has_its_parser_installed() {
        let config = shipped("kakehashi.toml");
        for entry in config.split("\n[languages.").skip(1) {
            let (language, settings) = entry.split_once(']').unwrap();
            if settings.contains("autoInstall = false") {
                assert!(PARSERS.contains(&language), "{language} is not installed");
            }
        }
    }

    #[test]
    fn every_file_in_config_is_shipped() {
        fn walk(directory: &Path, files: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, files);
                } else if path.extension().is_some() {
                    files.push(path);
                }
            }
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");
        let mut files = Vec::new();
        walk(&root, &mut files);
        files.sort();
        let mut shipped: Vec<_> = CONFIG.iter().map(|(path, _)| root.join(path)).collect();
        shipped.sort();
        assert_eq!(files, shipped);
    }
}
