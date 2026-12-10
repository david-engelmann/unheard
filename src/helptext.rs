//! The help and usage texts for the CLI commands.

pub const TOP_HELP: &str = "\
usage: unheard [-h] [-V] {score,inspect,completions} ...

positional arguments:
  {score,inspect,completions}
    score               score rules against tapes
    inspect             classify rules without scoring tapes
    completions         generate shell completion scripts

options:
  -h, --help            show this help message and exit
  -V, --version         show version and exit
";

pub const TOP_USAGE: &str = "usage: unheard [-h] [-V] {score,inspect,completions} ...";

pub const SCORE_HELP: &str = "\
usage: unheard score [-h] [-o OUTPUT] [--format {json,table,markdown,github}]
                     [--fail-on-violations]
                     rules tapes

positional arguments:
  rules
  tapes

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
                        write output atomically to OUTPUT
  --format {json,table,markdown,github}
                        output format (default: json)
  --fail-on-violations  exit 3 when any scored rule has violations
";

pub const SCORE_USAGE: &str = "usage: unheard score [-h] [-o OUTPUT] [--format {json,table,markdown,github}] [--fail-on-violations] rules tapes";

pub const INSPECT_HELP: &str = "\
usage: unheard inspect [-h] [-o OUTPUT] [--format {json,table}] rules

positional arguments:
  rules

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
                        write output atomically to OUTPUT
  --format {json,table}
                        output format (default: json)
";

pub const INSPECT_USAGE: &str =
    "usage: unheard inspect [-h] [-o OUTPUT] [--format {json,table}] rules";

pub const COMPLETIONS_HELP: &str = "\
usage: unheard completions [-h] {bash,zsh,fish,powershell}

positional arguments:
  {bash,zsh,fish,powershell}

options:
  -h, --help            show this help message and exit
";

pub const COMPLETIONS_USAGE: &str = "usage: unheard completions [-h] {bash,zsh,fish,powershell}";
