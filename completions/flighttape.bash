# bash completion for flighttape
_flighttape() {
    local cur prev sub sub_opts line
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    if [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "convert convert-dir validate digest verify play compare rollup slice screen export-html completions mcp mcp-config -h --help -V --version" -- "${cur}") )
        return 0
    fi
    sub="${COMP_WORDS[1]}"
    sub_opts="-h --help"
    case "${sub}" in
        convert) sub_opts="--harness --classify-tools -o --output -h --help" ;;
        convert-dir) sub_opts="--harness --classify-tools -o --output-dir -h --help" ;;
        validate) sub_opts="-h --help" ;;
        digest) sub_opts="-h --help" ;;
        verify) sub_opts="-h --help" ;;
        play) sub_opts="-h --help" ;;
        compare) sub_opts="--check -h --help" ;;
        rollup) sub_opts="-h --help" ;;
        slice) sub_opts="--from --to --kind -o --output -h --help" ;;
        screen) sub_opts="-o --output -h --help" ;;
        export-html) sub_opts="-o --output -h --help" ;;
        completions)
            if [[ "${cur}" == -* ]]; then
                COMPREPLY=( $(compgen -W "-h --help" -- "${cur}") )
            else
                COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "${cur}") )
            fi
            return 0
            ;;
        mcp) sub_opts="-h --help" ;;
        mcp-config)
            if [[ "${cur}" == -* ]]; then
                COMPREPLY=( $(compgen -W "-h --help" -- "${cur}") )
            else
                COMPREPLY=( $(compgen -W "claude-code codex cursor gemini" -- "${cur}") )
            fi
            return 0
            ;;
    esac
    case "${cur}" in
        -*)
            COMPREPLY=( $(compgen -W "${sub_opts}" -- "${cur}") )
            return 0
            ;;
    esac
    compopt -o filenames 2>/dev/null || true
    while IFS= read -r line; do
        COMPREPLY+=( "${line}" )
    done < <(compgen -f -- "${cur}")
}
complete -F _flighttape flighttape
