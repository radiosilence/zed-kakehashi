; /* bash */ `...`
((comment) @injection.language
  .
  [
    (raw_string_literal (raw_string_literal_content) @injection.content)
    (interpreted_string_literal (interpreted_string_literal_content) @injection.content)
    (expression_list . [
      (raw_string_literal (raw_string_literal_content) @injection.content)
      (interpreted_string_literal (interpreted_string_literal_content) @injection.content)
    ])
  ]
  (#lua-match? @injection.language "^/%*%s*[%w_]+%s*%*/$")
  (#gsub! @injection.language "^/%*%s*([%w_]+)%s*%*/$" "%1"))

; exec.Command("sh", "-c", `...`)
(call_expression
  function: (selector_expression) @_function
  arguments: (argument_list
    (interpreted_string_literal) @_shell
    .
    (interpreted_string_literal) @_flag
    .
    [
      (raw_string_literal (raw_string_literal_content) @injection.content)
      (interpreted_string_literal (interpreted_string_literal_content) @injection.content)
    ])
  (#any-of? @_function "exec.Command" "exec.CommandContext")
  (#any-of? @_shell "\"sh\"" "\"bash\"")
  (#eq? @_flag "\"-c\"")
  (#set! injection.language "bash"))
