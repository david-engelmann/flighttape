# fish completion for flighttape
complete -c flighttape -n '__fish_use_subcommand' -a 'convert' -d 'convert a session file to a tape'
complete -c flighttape -n '__fish_use_subcommand' -a 'convert-dir' -d 'convert every session file in a directory'
complete -c flighttape -n '__fish_use_subcommand' -a 'validate' -d 'validate a tape file'
complete -c flighttape -n '__fish_use_subcommand' -a 'play' -d 'play a tape back as a timeline'
complete -c flighttape -n '__fish_use_subcommand' -a 'digest' -d 'print a tape digest'
complete -c flighttape -n '__fish_use_subcommand' -a 'verify' -d 'check a tape against a digest'
complete -c flighttape -n '__fish_use_subcommand' -a 'compare' -d 'compare two tapes'
complete -c flighttape -n '__fish_use_subcommand' -a 'rollup' -d 'roll up every tape in a directory'
complete -c flighttape -n '__fish_use_subcommand' -a 'slice' -d 'cut a slice out of a tape'
complete -c flighttape -n '__fish_use_subcommand' -a 'screen' -d 'screen a tape for absolute paths'
complete -c flighttape -n '__fish_use_subcommand' -a 'export-html' -d 'export a tape as a standalone offline HTML viewer'
complete -c flighttape -n '__fish_use_subcommand' -a 'completions' -d 'print shell completion script'
complete -c flighttape -n '__fish_use_subcommand' -a 'mcp' -d 'run local stdio MCP server'
complete -c flighttape -n '__fish_use_subcommand' -a 'mcp-config' -d 'print MCP client configuration snippet'
complete -c flighttape -s h -l help -d 'Show help'
complete -c flighttape -s V -l version -d 'Show version'
complete -c flighttape -n '__fish_seen_subcommand_from convert' -l 'harness' -r -a 'auto claude-code codex gemini openai-jsonl'
complete -c flighttape -n '__fish_seen_subcommand_from convert' -l 'classify-tools' -d 'Annotate tool_call events with tool_class'
complete -c flighttape -n '__fish_seen_subcommand_from convert' -s 'o' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from convert' -l 'output' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from convert-dir' -l 'harness' -r -a 'auto claude-code codex gemini openai-jsonl'
complete -c flighttape -n '__fish_seen_subcommand_from convert-dir' -l 'classify-tools' -d 'Annotate tool_call events with tool_class'
complete -c flighttape -n '__fish_seen_subcommand_from convert-dir' -s 'o' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from convert-dir' -l 'output-dir' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from compare' -l 'check' -d 'Exit 1 when outcomes or events differ'
complete -c flighttape -n '__fish_seen_subcommand_from slice' -l 'from' -r
complete -c flighttape -n '__fish_seen_subcommand_from slice' -l 'to' -r
complete -c flighttape -n '__fish_seen_subcommand_from slice' -l 'kind' -r -a 'session_start message tool_call tool_result diff spend note session_end'
complete -c flighttape -n '__fish_seen_subcommand_from slice' -s 'o' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from slice' -l 'output' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from screen' -s 'o' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from screen' -l 'output' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from export-html' -s 'o' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from export-html' -l 'output' -r -F
complete -c flighttape -n '__fish_seen_subcommand_from completions' -f -a 'bash zsh fish powershell'
complete -c flighttape -n '__fish_seen_subcommand_from mcp-config' -f -a 'claude-code codex cursor gemini'
