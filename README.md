# zed-kakehashi

Highlighting, diagnostics and completion in [Zed](https://zed.dev) for code embedded in other files, such as the shell in a GitHub Actions `run:` block, a Taskfile, a mise task or a Pulumi `Command`, from the [kakehashi](https://github.com/atusy/kakehashi) language server.

## Why

Zed finds embedded code with queries built into each language, and neither settings nor extensions can add to those of a built-in language. YAML's know only the JavaScript of `actions/github-script`, and TypeScript's know no shell, so most scripts in a pipeline are one long string. An extension can attach a language server to a built-in language, though, and Zed draws a server's semantic tokens over its own colours. kakehashi finds embedded code with queries you write, returns tokens for it, and passes it on to the language servers you choose, such as bash-language-server.

## Setting up

1. Install [kakehashi](https://github.com/atusy/kakehashi#readme) and any language servers it should start, on the `PATH` of your shell.
2. Write `~/.config/kakehashi/kakehashi.toml`, described below.
3. In Zed, run **zed: install dev extension** from the command palette and choose this repository's directory.
4. Turn semantic tokens on for the languages you want, in Zed's settings. They are off by default.

```json
{
  "languages": {
    "YAML": { "semantic_tokens": "combined" }
  }
}
```

### Languages

Zed's files reach kakehashi under names of their own, `yaml_host` for YAML and so on, because kakehashi would otherwise also recolour the parts of the file that Zed already handles. Each needs an entry that gives its parser and its queries:

```toml
[languages.yaml_host]
base = "yaml"
queries = [
  { kind = "highlights", path = "./host/highlights.scm" },
  { kind = "injections", path = "./host/yaml.scm" },
]
```

An empty `highlights.scm` leaves the file itself to Zed. The names are `bash_host`, `javascript_host`, `json_host`, `toml_host`, `tsx_host`, `typescript_host` and `yaml_host`, and Docker Compose files are `yaml_host`. kakehashi does not download the parser for a `base` by itself; `kakehashi language install yaml` does.

[radiosilence/dotfiles](https://github.com/radiosilence/dotfiles/tree/main/config.d/kakehashi) has a full configuration.

## Settings

| Setting                                | Default                                                                              |
| -------------------------------------- | ------------------------------------------------------------------------------------ |
| `lsp.kakehashi.binary.path`            | `kakehashi` on the `PATH`. With a path set, Zed also takes `arguments` as given      |
| `lsp.kakehashi.binary.arguments`       | `--config-file` with `kakehashi/kakehashi.toml` in `$XDG_CONFIG_HOME` or `~/.config` |
| `lsp.kakehashi.binary.env`             | Added to the shell's environment                                                     |
| `lsp.kakehashi.initialization_options` | None                                                                                 |

Naming the configuration file stops kakehashi from also reading a `kakehashi.toml` in the project, which can name any program to run.

## Beside zed-askama

[zed-askama](https://github.com/radiosilence/zed-askama) attaches to HTML, Rust and Askama files, and this extension to none of them, so the two never answer for the same file.

## Licence

MIT, in [LICENSE](LICENSE).
