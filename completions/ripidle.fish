complete -c ripidle -f

complete -c ripidle -s c -l config -d "Specify configuration file" -r -F
complete -c ripidle -s h -l help -d "Print help information"
complete -c ripidle -s v -l version -d "Print version information"

complete -c ripidle -n "__fish_use_subcommand" -a "reload" -d "Reload configuration file"
complete -c ripidle -n "__fish_use_subcommand" -a "stop" -d "Stop running ripidle daemon"
complete -c ripidle -n "__fish_use_subcommand" -a "load" -d "Load a specific configuration file"

complete -c ripidle -n "__fish_seen_subcommand_from load" -F
