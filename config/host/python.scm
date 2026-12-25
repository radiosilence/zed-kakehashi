; script = """...""" under a comment that names its language: # bash
((comment) @injection.language
  .
  (expression_statement (assignment right: (string (string_content) @injection.content)))
  (#match? @injection.language "^#\\s*(awk|bash|css|graphql|html|javascript|json|lua|python|sh|sql|toml|typescript|xml|yaml|zsh)\\s*$")
  (#gsub! @injection.language "^#%s*(%w+)%s*$" "%1"))

; run(  # bash
;     "...")
(argument_list
  (comment) @injection.language
  .
  (string (string_content) @injection.content)
  (#match? @injection.language "^#\\s*(awk|bash|css|graphql|html|javascript|json|lua|python|sh|sql|toml|typescript|xml|yaml|zsh)\\s*$")
  (#gsub! @injection.language "^#%s*(%w+)%s*$" "%1"))

; subprocess.run("...", shell=True)
(call
  function: (attribute object: (identifier) @_module)
  arguments: (argument_list
    .
    (string (string_content) @injection.content)
    (keyword_argument name: (identifier) @_name value: (true)))
  (#eq? @_module "subprocess")
  (#eq? @_name "shell")
  (#set! injection.language "bash"))

; os.system("...")
(call
  function: (attribute object: (identifier) @_module attribute: (identifier) @_function)
  arguments: (argument_list . (string (string_content) @injection.content))
  (#eq? @_module "os")
  (#any-of? @_function "system" "popen")
  (#set! injection.language "bash"))
