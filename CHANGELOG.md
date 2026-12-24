# Changelog

## 0.1.0

### Added

- **kakehashi runs for the languages that scripts are embedded in.** It attaches to YAML, Docker Compose, TOML, JSON, JavaScript, TypeScript, TSX and shell files, each under a name of its own so that kakehashi can be configured to leave the file itself to Zed.
- **The parsers for those files are installed before kakehashi starts.** kakehashi does not install them itself, and without one it finds nothing in that kind of file.
