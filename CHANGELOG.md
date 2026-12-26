# Changelog

## 0.4.0

### Added

- **The latest kakehashi is downloaded when there is none on the `PATH`**, where the extension used to stop with an error. One on the `PATH` is still used first. Language servers for embedded code are not downloaded.

### Changed

- **bash-lsp is now called bash-ls-rs**, and the extension looks for it by that name only.

### Fixed

- **Formatting a file leaves its embedded code alone.** With `shfmt` installed, formatting through kakehashi could move a script onto the line of its `run: |` and take off its indentation, which broke the YAML.

## 0.3.0

### Added

- **bash-lsp is used for shell when it is on the `PATH`.** It reports problems without the half second that bash-language-server waits after an edit, checks every script in a file that was open when Zed started, and does not need Node. bash-language-server is still used when bash-lsp is not there.

## 0.2.1

### Fixed

- **A script with a heredoc in YAML is checked.** shellcheck cannot read a heredoc whose end is indented, so it reported that and nothing else. The indentation is now taken off first, except on Windows.
- **A `SHELLCHECK_PATH` set for bash-language-server is used again.** 0.2.0 passed its options in a way that made bash-language-server ignore the environment.
- **More of a Taskfile's commands are found**: `defer`, `status`, `preconditions`, `{ sh: ... }`, and tasks that are only a command or a list of them.

## 0.2.0

### Added

- **It works without a configuration file.** The extension brings the queries that find embedded code, and starts bash-language-server when it is on the `PATH`, with shellcheck set up for scripts in workflows. `~/.config/kakehashi/kakehashi.toml` is read after them, so an existing one still decides what it configures.
- **Markdown, Python, Go and Dockerfiles.** Fenced code, `RUN` instructions, strings passed to a shell, and strings after a comment that names their language.

### Changed

- **Parsers are kept in the extension's own directory** instead of kakehashi's, so they are installed again on the first start. A parser that was installed by hand has to be installed there too, or `KAKEHASHI_DATA_DIR` set to the directory that has it.

## 0.1.0

### Added

- **kakehashi runs for the languages that scripts are embedded in.** It attaches to YAML, Docker Compose, TOML, JSON, JavaScript, TypeScript, TSX and shell files, each under a name of its own so that kakehashi can be configured to leave the file itself to Zed.
- **The parsers for those files are installed before kakehashi starts.** kakehashi does not install them itself, and without one it finds nothing in that kind of file.
