//! Zero-dependency shell completion scripts for `unheard`.

/// Supported shell targets for `unheard completions <shell>`.
pub const SUPPORTED_SHELLS: [&str; 4] = ["bash", "zsh", "fish", "powershell"];

/// Return the static completion script for the named shell.
pub fn script_for(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(BASH),
        "zsh" => Some(ZSH),
        "fish" => Some(FISH),
        "powershell" => Some(POWERSHELL),
        _ => None,
    }
}

const BASH: &str = r#"_unheard_completions() {
    local cur prev subcmd
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    subcmd=""
    for w in "${COMP_WORDS[@]:1}"; do
        case "$w" in
            score|inspect|completions|mcp|mcp-config)
                subcmd="$w"
                break
                ;;
        esac
    done

    if [[ -z "$subcmd" ]]; then
        COMPREPLY=( $(compgen -W "score inspect completions mcp mcp-config -h --help -V --version" -- "$cur") )
        return 0
    fi

    case "$subcmd" in
        score)
            case "$prev" in
                --format)
                    COMPREPLY=( $(compgen -W "json table markdown github" -- "$cur") )
                    return 0
                    ;;
                -o|--output)
                    COMPREPLY=( $(compgen -f -- "$cur") )
                    return 0
                    ;;
            esac
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "-h --help -o --output --format --fail-on-violations" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        inspect)
            case "$prev" in
                --format)
                    COMPREPLY=( $(compgen -W "json table" -- "$cur") )
                    return 0
                    ;;
                -o|--output)
                    COMPREPLY=( $(compgen -f -- "$cur") )
                    return 0
                    ;;
            esac
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "-h --help -o --output --format" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        completions)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell -h --help" -- "$cur") )
            ;;
        mcp)
            COMPREPLY=( $(compgen -W "-h --help" -- "$cur") )
            ;;
        mcp-config)
            COMPREPLY=( $(compgen -W "claude-code codex cursor -h --help" -- "$cur") )
            ;;
    esac
}

complete -F _unheard_completions unheard
"#;

const ZSH: &str = r#"#compdef unheard

_unheard() {
    local -a commands
    commands=(
        'score:score rules against tapes'
        'inspect:classify rules without scoring tapes'
        'completions:generate shell completion scripts'
        'mcp:run local read-only stdio MCP server'
        'mcp-config:print MCP configuration snippet for an AI client'
    )

    _arguments -C \
        '(-h --help)'{-h,--help}'[show help message and exit]' \
        '(-V --version)'{-V,--version}'[show version and exit]' \
        '1:command:->cmd' \
        '*::arg:->args'

    case "$state" in
        cmd)
            _describe 'command' commands
            ;;
        args)
            case "$words[1]" in
                score)
                    _arguments \
                        '(-h --help)'{-h,--help}'[show help message and exit]' \
                        '(-o --output)'{-o,--output}'[write output atomically to file]:output file:_files' \
                        '--format[output format]:format:(json table markdown github)' \
                        '--fail-on-violations[exit 3 when any scored rule has violations]' \
                        '1:rules file:_files' \
                        '2:tapes directory:_files -/'
                    ;;
                inspect)
                    _arguments \
                        '(-h --help)'{-h,--help}'[show help message and exit]' \
                        '(-o --output)'{-o,--output}'[write output atomically to file]:output file:_files' \
                        '--format[output format]:format:(json table)' \
                        '1:rules file:_files'
                    ;;
                completions)
                    _arguments \
                        '(-h --help)'{-h,--help}'[show help message and exit]' \
                        '1:shell:(bash zsh fish powershell)'
                    ;;
                mcp)
                    _arguments '(-h --help)'{-h,--help}'[show help message and exit]'
                    ;;
                mcp-config)
                    _arguments \
                        '(-h --help)'{-h,--help}'[show help message and exit]' \
                        '1:client:(claude-code codex cursor)'
                    ;;
            esac
            ;;
    esac
}

_unheard "$@"
"#;

const FISH: &str = r#"complete -c unheard -f
complete -c unheard -n '__fish_use_subcommand' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_use_subcommand' -s V -l version -d 'show version and exit'
complete -c unheard -n '__fish_use_subcommand' -a score -d 'score rules against tapes'
complete -c unheard -n '__fish_use_subcommand' -a inspect -d 'classify rules without scoring tapes'
complete -c unheard -n '__fish_use_subcommand' -a completions -d 'generate shell completion scripts'
complete -c unheard -n '__fish_use_subcommand' -a mcp -d 'run local read-only stdio MCP server'
complete -c unheard -n '__fish_use_subcommand' -a mcp-config -d 'print MCP client configuration'

complete -c unheard -n '__fish_seen_subcommand_from score' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_seen_subcommand_from score' -s o -l output -r -F -d 'output file'
complete -c unheard -n '__fish_seen_subcommand_from score' -l format -x -a 'json table markdown github' -d 'output format'
complete -c unheard -n '__fish_seen_subcommand_from score' -l fail-on-violations -d 'exit 3 on violations'

complete -c unheard -n '__fish_seen_subcommand_from inspect' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_seen_subcommand_from inspect' -s o -l output -r -F -d 'output file'
complete -c unheard -n '__fish_seen_subcommand_from inspect' -l format -x -a 'json table' -d 'output format'

complete -c unheard -n '__fish_seen_subcommand_from completions' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_seen_subcommand_from completions' -a 'bash zsh fish powershell'

complete -c unheard -n '__fish_seen_subcommand_from mcp' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_seen_subcommand_from mcp-config' -s h -l help -d 'show help message and exit'
complete -c unheard -n '__fish_seen_subcommand_from mcp-config' -a 'claude-code codex cursor'
"#;

const POWERSHELL: &str = r#"Register-ArgumentCompleter -Native -CommandName unheard -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $tokens = $commandAst.CommandElements | ForEach-Object { $_.Extent.Text }
    $sub = $tokens | Where-Object { $_ -in @('score', 'inspect', 'completions', 'mcp', 'mcp-config') } | Select-Object -First 1
    $candidates = switch ($sub) {
        'score' { @('-h', '--help', '-o', '--output', '--format', '--fail-on-violations') }
        'inspect' { @('-h', '--help', '-o', '--output', '--format') }
        'completions' { @('bash', 'zsh', 'fish', 'powershell', '-h', '--help') }
        'mcp' { @('-h', '--help') }
        'mcp-config' { @('claude-code', 'codex', 'cursor', '-h', '--help') }
        default { @('score', 'inspect', 'completions', 'mcp', 'mcp-config', '-h', '--help', '-V', '--version') }
    }
    $candidates | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
"#;
