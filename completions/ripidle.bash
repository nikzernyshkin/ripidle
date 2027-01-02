_ripidle_completions() {
    local cur prev words cword
    if declare -F _init_completion >/dev/null 2>&1; then
        _init_completion || return
    else
        cur="${COMP_WORDS[COMP_CWORD]}"
        prev="${COMP_WORDS[COMP_CWORD - 1]}"
        words=("${COMP_WORDS[@]}")
        cword=$COMP_CWORD
    fi

    case "$prev" in
    -c | --config | load)
        compopt -o filenames 2>/dev/null
        COMPREPLY=($(compgen -f -- "$cur"))
        return 0
        ;;
    esac

    if [[ "${words[1]}" == "msg" ]]; then
        if [[ $cword -eq 2 ]]; then
            COMPREPLY=($(compgen -W "reload load stop" -- "$cur"))
        fi
        return 0
    fi

    if [[ $cword -eq 1 ]]; then
        COMPREPLY=($(compgen -W "-c --config -h --help -v --version msg" -- "$cur"))
        return 0
    fi
}

complete -F _ripidle_completions ripidle
