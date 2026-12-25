# zed-kakehashi

Highlighting, diagnostics and completion in [Zed](https://zed.dev) for code embedded in other files, such as the shell in a GitHub Actions `run:` block, a Taskfile, a mise task or a Pulumi `Command`, from the [kakehashi](https://github.com/atusy/kakehashi) language server.

| Zed | With kakehashi |
| --- | --- |
| ![A GitHub Actions step in Zed, its script in one colour](docs/yaml-without.png) | ![The same step with the script highlighted as shell](docs/yaml-with.png) |
| ![Shell and awk in TypeScript templates, each in one colour](docs/typescript-without.png) | ![The same templates highlighted as shell and awk](docs/typescript-with.png) |

The second column is what the [example configuration](#example-configuration) below gives.

## Why

Zed finds embedded code with queries built into each language, and neither settings nor extensions can add to those of a built-in language. YAML's know only the JavaScript of `actions/github-script`, and TypeScript's know no shell, so most scripts in a pipeline are one long string. An extension can attach a language server to a built-in language, though, and Zed draws a server's semantic tokens over its own colours. kakehashi finds embedded code with queries you write, returns tokens for it, and passes it on to the language servers you choose, such as bash-language-server.

## Setting up

This sets up shell in YAML, and any language in a TypeScript template that names it.

1. Install kakehashi, bash-language-server, and the parser of any language to find that is not in [the table below](#adding-a-kind-of-file), which here is awk. With [mise](https://mise.jdx.dev), for example:

   ```sh
   mise use -g node github:atusy/kakehashi npm:bash-language-server
   kakehashi language install awk
   ```

2. Write the four files under [Example configuration](#example-configuration).
3. Install **Kakehashi** from **zed: extensions** in Zed's command palette. Until it is listed there, clone this repository, run **zed: install dev extension** and choose the clone.
4. Turn semantic tokens on in Zed's settings. They are off by default.

   ```json
   {
     "languages": {
       "TypeScript": { "semantic_tokens": "combined" },
       "YAML": { "semantic_tokens": "combined" }
     }
   }
   ```

5. Restart Zed if it was open during step 1. It reads a project's `PATH` when the project opens, and until then reports that kakehashi is not on it.

### Example configuration

`~/.config/kakehashi/kakehashi.toml` names the files to look in and the language servers to start:

```toml
# One for each language to find. With autoInstall on, kakehashi looks for the
# parser when it first meets the language, and a file that Zed asks about
# meanwhile can stay plain until it is edited.
[languages.bash]
autoInstall = false

[languages.awk]
autoInstall = false

[languages.yaml_host]
base = "yaml"
queries = [
  { kind = "highlights", path = "./host/highlights.scm" },
  { kind = "injections", path = "./host/yaml.scm" },
]

[languages.typescript_host]
base = "typescript"
queries = [
  { kind = "highlights", path = "./host/highlights.scm" },
  { kind = "injections", path = "./host/typescript.scm" },
]

[languageServers.bash-language-server]
cmd = ["env", "SHELLCHECK_PATH=", "bash-language-server", "start"]
languages = ["bash"]
```

`~/.config/kakehashi/host/highlights.scm` is empty but for a comment, which leaves the file itself to Zed:

```scheme
; Zed highlights the host file.
```

`~/.config/kakehashi/host/yaml.scm` finds shell by its key:

```scheme
; run: |
((block_mapping_pair
  key: (flow_node) @_key
  value: (block_node (block_scalar) @injection.content))
  (#any-of? @_key "run" "cmd" "sh" "before_script" "after_script")
  (#set! injection.language "bash")
  (#offset! @injection.content 0 1 0 0))

; run: npm ci
((block_mapping_pair
  key: (flow_node) @_key
  value: (flow_node (plain_scalar (string_scalar) @injection.content)))
  (#any-of? @_key "run" "cmd" "sh" "before_script" "after_script")
  (#set! injection.language "bash"))

; script:
;   - npm ci
((block_mapping_pair
  key: (flow_node) @_key
  value: (block_node (block_sequence (block_sequence_item
    (flow_node (plain_scalar (string_scalar) @injection.content))))))
  (#any-of? @_key "script" "before_script" "after_script" "cmds")
  (#set! injection.language "bash"))

; script:
;   - |
((block_mapping_pair
  key: (flow_node) @_key
  value: (block_node (block_sequence (block_sequence_item
    (block_node (block_scalar) @injection.content)))))
  (#any-of? @_key "script" "before_script" "after_script" "cmds")
  (#set! injection.language "bash")
  (#offset! @injection.content 0 1 0 0))
```

`script` counts only as a list, as GitLab CI writes it, because the `script: |` of `actions/github-script` is JavaScript.

`~/.config/kakehashi/host/typescript.scm` takes the language from a comment before a template:

```scheme
; /* bash */ `...`
((comment) @injection.language
  .
  (template_string) @injection.content
  (#lua-match? @injection.language "^/%*%s*[%w_]+%s*%*/$")
  (#gsub! @injection.language "^/%*%s*([%w_]+)%s*%*/$" "%1")
  (#set! injection.include-children)
  (#offset! @injection.content 0 1 0 -1))
```

### A fuller configuration

[radiosilence/dotfiles](https://github.com/radiosilence/dotfiles/tree/main/config.d/kakehashi) also covers mise tasks, `package.json` scripts, Pulumi commands, ConfigMaps and heredocs, and does two things the example leaves out:

- It runs shellcheck, through a wrapper. Without one, shellcheck reports the file's own `${{ }}` and `${}` as mistakes in the script, so the example turns it off.

  ![shellcheck reporting, in a workflow's script, that a > meant as a comparison redirects to a file](docs/shellcheck.png)

- It keeps a template's `${}` from the shell parser. In the example, one that is not valid shell, such as `${server.address}`, can spoil the colours after it.

## Using it

Open a workflow, and the script under `run:` has the colours of a shell file. Completion, hover and go to definition work inside it too.

In TypeScript, name the language in a comment before the template:

```ts
const install = /* bash */ `
set -euo pipefail
for unit in $units; do systemctl enable "$unit"; done
`;

const report = /* awk */ `/error/ { count++ } END { print count }`;
```

The name is one that `kakehashi language list` prints. For a language other than these two, install its parser as in step 1 and add an entry like awk's to `kakehashi.toml`.

### Adding a place to look

A query matches the syntax tree of the file, which **dev: open syntax tree view** shows in Zed. Capture the embedded text as `@injection.content`, and name its language with `(#set! injection.language "bash")` or capture that as `@injection.language`. `#offset!` trims delimiters, such as the `|` of a YAML block and the backticks of a template above.

Restart the server with **editor: restart language server** to load a changed query. **dev: open language server logs** shows any that kakehashi could not read.

### Adding a kind of file

The extension opens each file under a name of its own, `yaml_host` for YAML, because kakehashi would otherwise also recolour the parts that Zed already handles. To look in another kind of file, add a `[languages.<name>]` entry like those above and turn `semantic_tokens` on for it in Zed:

| Zed language         | Name              | Parser       |
| -------------------- | ----------------- | ------------ |
| Docker Compose, YAML | `yaml_host`       | `yaml`       |
| JavaScript           | `javascript_host` | `javascript` |
| JSON                 | `json_host`       | `json`       |
| Shell Script         | `bash_host`       | `bash`       |
| TOML                 | `toml_host`       | `toml`       |
| TSX                  | `tsx_host`        | `tsx`        |
| TypeScript           | `typescript_host` | `typescript` |

The extension installs these parsers before it starts kakehashi, so its first start can take half a minute. Zed does not ask it to when `lsp.kakehashi.binary.path` is set; install them with `kakehashi language install` then.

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
