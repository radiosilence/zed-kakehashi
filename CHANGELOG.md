# Changelog

## 0.2.1

### Fixed

- **A heredoc in YAML is no longer reported as an error.** shellcheck cannot read one whose end is indented, and said so on every script that has one. Those scripts are now left unchecked.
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
