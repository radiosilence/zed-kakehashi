//! The Zed extension for kakehashi, a language server for code embedded in
//! other files. It finds the binary, installs the parsers of the files it is
//! attached to and names the configuration file; what counts as embedded code is
//! that file's to say.

use zed_extension_api::serde_json::Value;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{
    self as zed, Command, LanguageServerId, LanguageServerInstallationStatus, Worktree,
};

/// The server's name in `extension.toml`, in the user's `lsp` settings and on
/// `PATH`.
const SERVER: &str = "kakehashi";

/// The parsers behind the `language_ids` in `extension.toml`. kakehashi can
/// install the parser of an embedded language itself, but not of a language that
/// its configuration names as a `base`, as it does for each of these.
const PARSERS: [&str; 7] = [
    "bash",
    "javascript",
    "json",
    "toml",
    "tsx",
    "typescript",
    "yaml",
];

/// The user's configuration file. Naming it stops kakehashi from also reading
/// `kakehashi.toml` in the project, which could name any program to run. Of two
/// variables with one name in `env`, the later wins, as it does for a process.
fn config_file(env: &[(String, String)]) -> zed::Result<String> {
    let variable = |name: &str| {
        env.iter()
            .rev()
            .find(|(key, value)| key == name && !value.is_empty())
            .map(|(_, value)| value.as_str())
    };
    let config = match (variable("XDG_CONFIG_HOME"), variable("HOME")) {
        (Some(config), _) => config.to_owned(),
        (None, Some(home)) => format!("{home}/.config"),
        (None, None) => return Err("neither XDG_CONFIG_HOME nor HOME is set".into()),
    };
    Ok(format!("{config}/kakehashi/kakehashi.toml"))
}

struct KakehashiExtension;

impl zed::Extension for KakehashiExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        server: &LanguageServerId,
        worktree: &Worktree,
    ) -> zed::Result<Command> {
        let command = worktree
            .which(SERVER)
            .ok_or("kakehashi is not on PATH; install it or set lsp.kakehashi.binary.path")?;
        // Zed does not ask the extension for a command when the settings name a
        // path, so only arguments and environment can be set here.
        let (args, configured_env) = LspSettings::for_worktree(SERVER, worktree)
            .ok()
            .and_then(|settings| settings.binary)
            .map(|binary| (binary.arguments, binary.env))
            .unwrap_or_default();
        // The shell's environment, so that kakehashi finds the language servers
        // it starts, then the user's additions to it.
        let mut env = worktree.shell_env();
        env.extend(configured_env.into_iter().flatten());
        let args = match args {
            Some(args) => args,
            None => vec!["--config-file".into(), config_file(&env)?],
        };
        // Installing a parser that is there already takes no time or network. One
        // that cannot be installed costs only its own kind of file, so kakehashi
        // starts regardless, and logs which language it could not load.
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
    use super::{PARSERS, config_file};

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn config_file_follows_xdg_then_home() {
        let both = env(&[("HOME", "/home/a"), ("XDG_CONFIG_HOME", "/config")]);
        assert_eq!(
            config_file(&both).unwrap(),
            "/config/kakehashi/kakehashi.toml"
        );
        let empty = env(&[("HOME", "/home/a"), ("XDG_CONFIG_HOME", "")]);
        assert_eq!(
            config_file(&empty).unwrap(),
            "/home/a/.config/kakehashi/kakehashi.toml"
        );
        let overridden = env(&[("HOME", "/home/a"), ("HOME", "/home/b")]);
        assert_eq!(
            config_file(&overridden).unwrap(),
            "/home/b/.config/kakehashi/kakehashi.toml"
        );
        assert!(config_file(&[]).is_err());
    }

    #[test]
    fn every_host_has_its_parser_installed() {
        let mut hosts: Vec<_> = include_str!("../extension.toml")
            .lines()
            .filter_map(|line| line.strip_suffix("_host\"")?.rsplit('"').next())
            .collect();
        hosts.sort_unstable();
        hosts.dedup();
        assert_eq!(hosts, PARSERS);
    }
}
