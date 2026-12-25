# zed-kakehashi

Highlighting, diagnostics and completion in [Zed](https://zed.dev) for code embedded in other files, such as the shell in a GitHub Actions `run:` block, a Taskfile, a mise task or a Pulumi `Command`, from the [kakehashi](https://github.com/atusy/kakehashi) language server.

| Zed | With kakehashi |
| --- | --- |
| ![A GitHub Actions step in Zed, its script in one colour](docs/yaml-without.png) | ![The same step with the script highlighted as shell](docs/yaml-with.png) |
| ![Shell and awk in TypeScript templates, each in one colour](docs/typescript-without.png) | ![The same templates highlighted as shell and awk](docs/typescript-with.png) |

And with [shellcheck](https://www.shellcheck.net) installed, a comparison that is a redirect:

![shellcheck reporting, in a workflow's script, that a > meant as a comparison redirects to a file](docs/shellcheck.png)

## Why

Zed finds embedded code with queries built into each language, and neither settings nor extensions can add to those of a built-in language. YAML's know only the JavaScript of `actions/github-script`, and TypeScript's know no shell, so most scripts in a pipeline are one long string. An extension can attach a language server to a built-in language, though, and Zed draws a server's semantic tokens over its own colours. kakehashi finds embedded code with queries, returns tokens for it, and passes it on to other language servers, such as bash-ls-rs. This extension brings the queries.

## Setting up

1. Install **Kakehashi** from **zed: extensions** in Zed's command palette. Until it is listed there, clone this repository, run **zed: install dev extension** and choose the clone.

   It uses the kakehashi on the `PATH`, and if there is none downloads the latest release, which it looks for each time Zed starts. On Linux that one needs glibc 2.39, as in Ubuntu 24.04 and Debian 13; on an older system, build [kakehashi](https://github.com/atusy/kakehashi) and put it on the `PATH`. kakehashi compiles its parsers, so it needs a C compiler, such as the one `xcode-select --install` gives on macOS.

2. For the language server features in shell, install [bash-ls-rs](https://github.com/radiosilence/bash-ls-rs) and [shellcheck](https://www.shellcheck.net), as below. Highlighting works without them.
3. Turn semantic tokens on in Zed's settings for the kinds of file to colour. They are off by default, and an extension cannot turn them on. The language server features work without them.

   ```json
   {
     "languages": {
       "Dockerfile": { "semantic_tokens": "combined" },
       "TypeScript": { "semantic_tokens": "combined" },
       "YAML": { "semantic_tokens": "combined" }
     }
   }
   ```

The first start installs the parsers of the files below, which takes about 20 seconds.

### Shell

bash-ls-rs gives completion, hover, go to definition, references, renaming, function signatures and refactoring, and reports shellcheck's findings with their fixes. With Homebrew, which installs shellcheck along with it:

```sh
brew install radiosilence/tap/bash-ls-rs
```

Or with [mise](https://mise.jdx.dev):

```sh
mise use -g github:radiosilence/bash-ls-rs shellcheck node
```

Or with Rust, and shellcheck from your package manager:

```sh
cargo install --locked bash-ls-rs
```

`node` is optional: with it, scripts that hold an indented heredoc are checked too.

There is nothing to configure. The extension looks for `bash-ls-rs` on the `PATH`, then for [bash-language-server](https://github.com/bash-lsp/bash-language-server), which works in its place but waits half a second after each edit before it reports anything. Neither is downloaded. If Zed was open, restart it, since it reads a project's `PATH` when the project opens.

This covers shell inside other files. For shell scripts themselves Zed runs a `bash-language-server` of its own, which can be bash-ls-rs too. Give the path that `which bash-ls-rs` prints:

```json
{
  "lsp": {
    "bash-language-server": {
      "binary": { "path": "/opt/homebrew/bin/bash-ls-rs", "arguments": ["start"] }
    }
  }
}
```

## What it finds

| Zed language                | Name                                                | Embedded code                                                                                                                                                      |
| --------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Docker Compose, YAML        | `yaml_host`                                         | Shell where GitHub Actions, GitLab CI, Taskfile and Pulumi hold it; files in a ConfigMap, by the extension in their key                          |
| Dockerfile                  | `dockerfile_host`                                   | Shell in `RUN`, and in the shell form of `CMD`, `ENTRYPOINT` and `HEALTHCHECK`                                                                                     |
| Go                          | `go_host`                                           | Strings after a comment that names their language; shell in `exec.Command("sh", "-c", ...)`                                                                        |
| JavaScript, TSX, TypeScript | `javascript_host`, `tsx_host`, `typescript_host`    | Templates after a comment that names their language; shell in Pulumi `Command` resources and in templates that open like a script                                  |
| JSON                        | `json_host`                                         | Shell in `package.json` scripts                                                                                                                                    |
| Markdown                    | `markdown_host`                                     | Fenced code                                                                                                                                                        |
| Python                      | `python_host`                                       | Strings after a comment that names their language; shell in `os.system` and in `subprocess` calls with `shell=True`                                               |
| Shell Script                | `bash_host`                                         | Heredocs written to a file, by its extension, or as a script                                                                                                       |
| TOML                        | `toml_host`                                         | Shell in mise tasks                                                                                                                                                |

A comment names a language as `kakehashi language list` prints it, right before the string:

```ts
const report = /* awk */ `/error/ { count++ } END { print count }`;
```

```python
# bash
install = """
for unit in $units; do systemctl enable "$unit"; done
"""
```

The `${}` of a JavaScript template are left out of the script around them when it is coloured.

## Configuring it

It works without any configuration. These are the defaults, and where each is changed:

| Default | Change it with |
| --- | --- |
| Shell goes to bash-ls-rs, or to bash-language-server if only that is on the `PATH` | `languageServers.bash-language-server`, the name of both |
| No other embedded language has a server | An entry in `languageServers` |
| Code is looked for in every kind of file [above](#what-it-finds) | `languages.<name>.queries`, by the name in that table |
| Embedded code is not formatted, because its indentation in the file would be lost | `languages._.layers.aggregation."textDocument/formatting"` |
| shellcheck leaves out what comes of a script being part of another file | `SHELLCHECK_ARGUMENTS` in `binary.env` |

In Zed's settings, kakehashi's options go in `initialization_options`. This one runs bash-language-server for shell, adds a server for Python, and stops looking in JSON:

```json
{
  "lsp": {
    "kakehashi": {
      "initialization_options": {
        "languageServers": {
          "bash-language-server": { "cmd": ["bash-language-server", "start"] },
          "pyright": { "cmd": ["pyright-langserver", "--stdio"], "languages": ["python"] }
        },
        "languages": {
          "json_host": { "queries": [] }
        }
      }
    }
  }
}
```

Options you leave out keep their defaults. To have no server for shell, and only the colours, give its entry `"enabled": false` in place of `cmd`.

To use the same configuration in other editors, put it in `~/.config/kakehashi/kakehashi.toml`:

```toml
[languageServers.bash-language-server]
cmd = ["bash-language-server", "start"]

[languages.json_host]
queries = []
```

The extension's own files, in [`config/`](config), are read first, then that one, then Zed's settings, and the last to set an option wins. A `kakehashi.toml` in the project is not read, because it can name any program to run. Restart the server with **editor: restart language server** after a change. kakehashi's [documentation](https://github.com/atusy/kakehashi/blob/main/docs/README.md) lists every option.

### Adding a language server

kakehashi starts its own language servers, from the `PATH`. It cannot use one that Zed or another extension has downloaded, because those are kept in Zed's own directories, so install the server yourself. An entry says how to start it and which embedded languages it is for:

```toml
[languageServers.pyright]
cmd = ["pyright-langserver", "--stdio"]
languages = ["python"]
```

bash-language-server, unlike bash-ls-rs, checks only the last of the scripts it is given while it starts. In a file that was open when Zed started, a script is checked once it is edited or the file is opened again; files opened later are checked whole.

### shellcheck

shellcheck is set up through two variables, which you can set in the shell or in `lsp.kakehashi.binary.env`:

- `SHELLCHECK_ARGUMENTS` leaves out the findings that come from a script being part of another file. The list is in [`src/lib.rs`](src/lib.rs).
- `SHELLCHECK_PATH` is [`config/shellcheck.cjs`](config/shellcheck.cjs). shellcheck cannot read a heredoc whose end is indented, as every one in YAML is, so this takes the indentation off first. It needs `node` on the `PATH`, and does not work on Windows, where such a heredoc is reported as an error. In a TOML or Python string, which keeps its indentation, a heredoc broken by it is not reported. An empty value turns shellcheck off.

bash-language-server, again unlike bash-ls-rs, ignores both if your configuration has `settings` for it.

### Adding a place to look

A host is a kind of file that embedded code is found in, by the name in the table above. kakehashi knows it by a name of its own because it would otherwise also recolour the parts that Zed already handles. Its queries are replaced as a whole, so copy the host's query from `config/host` beside your configuration, add to it, and name both files:

```toml
[languages.yaml_host]
queries = [
  { kind = "highlights", path = "./host/highlights.scm" },
  { kind = "injections", path = "./host/yaml.scm" },
]
```

`highlights.scm` stays empty, which leaves the file itself to Zed. An injection query matches the syntax tree of the file, which **dev: open syntax tree view** shows in Zed:

```scheme
; deploy: |
((block_mapping_pair
  key: (flow_node) @_key
  value: (block_node (block_scalar) @injection.content))
  (#eq? @_key "deploy")
  (#set! injection.language "bash")
  (#offset! @injection.content 0 1 0 0))
```

**dev: open language server logs** shows any query that kakehashi could not read.

### Formatting on save

kakehashi offers to format, and Zed asks the first language server that does. Where another extension brings the formatter, as for TOML, put kakehashi last:

```json
{
  "languages": {
    "TOML": { "language_servers": ["...", "kakehashi"] }
  }
}
```

## Settings

| Setting                                | Default                                                                                                                |
| -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `lsp.kakehashi.binary.path`            | `kakehashi` on the `PATH`, or else a downloaded one. With a path set, Zed does not ask the extension, so its configuration and parsers are unused |
| `lsp.kakehashi.binary.arguments`       | `--config-file` for each file in use: the extension's, then `kakehashi/kakehashi.toml` in `$XDG_CONFIG_HOME` or `~/.config` |
| `lsp.kakehashi.binary.env`             | Added to the shell's environment                                                                                       |
| `lsp.kakehashi.initialization_options` | None. Takes the same options as `kakehashi.toml`, and overrides every file                                               |

Parsers, and kakehashi if it is downloaded, are kept in the extension's own directory. Set `KAKEHASHI_DATA_DIR`, in the shell or in `binary.env`, to keep them elsewhere.

## Beside zed-askama

[zed-askama](https://github.com/radiosilence/zed-askama) attaches to HTML, Rust and Askama files, and this extension to none of them, so the two never answer for the same file.

## Licence

MIT, in [LICENSE](LICENSE).
