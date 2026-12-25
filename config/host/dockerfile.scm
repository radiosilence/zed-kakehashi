; RUN, and the shell form of CMD, ENTRYPOINT and HEALTHCHECK
((_ (shell_command) @injection.content .)
  (#set! injection.language "bash")
  (#set! injection.include-children))

; RUN <<EOF
((run_instruction (heredoc_block) @injection.content)
  (#set! injection.language "bash")
  (#set! injection.include-children))
