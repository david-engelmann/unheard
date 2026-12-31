//! The help and usage texts for the CLI commands.

/// The text `unheard --help` prints.
pub const TOP_HELP: &str = "\
usage: unheard [-h] [-V] {score,inspect,completions,mcp,mcp-config} ...

positional arguments:
  {score,inspect,completions,mcp,mcp-config}
    score               score rules against tapes
    inspect             classify rules without scoring tapes
    completions         generate shell completion scripts
    mcp                 run local read-only stdio MCP server
    mcp-config          print MCP configuration for an AI client

options:
  -h, --help            show this help message and exit
  -V, --version         show version and exit
";

/// The usage line printed above a top level argument error.
pub const TOP_USAGE: &str =
    "usage: unheard [-h] [-V] {score,inspect,completions,mcp,mcp-config} ...";

/// The text `unheard score --help` prints.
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

/// The usage line printed above a `score` argument error.
pub const SCORE_USAGE: &str = "usage: unheard score [-h] [-o OUTPUT] [--format {json,table,markdown,github}] [--fail-on-violations] rules tapes";

/// The text `unheard inspect --help` prints.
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

/// The usage line printed above an `inspect` argument error.
pub const INSPECT_USAGE: &str =
    "usage: unheard inspect [-h] [-o OUTPUT] [--format {json,table}] rules";

/// The text `unheard completions --help` prints.
pub const COMPLETIONS_HELP: &str = "\
usage: unheard completions [-h] {bash,zsh,fish,powershell}

positional arguments:
  {bash,zsh,fish,powershell}

options:
  -h, --help            show this help message and exit
";

/// The usage line printed above a `completions` argument error.
pub const COMPLETIONS_USAGE: &str = "usage: unheard completions [-h] {bash,zsh,fish,powershell}";

/// The text `unheard mcp --help` prints.
pub const MCP_HELP: &str = "\
usage: unheard mcp [-h]

Run a local read-only JSON-RPC 2.0 MCP server over stdin/stdout.

options:
  -h, --help            show this help message and exit
";

/// The usage line printed above an `mcp` argument error.
pub const MCP_USAGE: &str = "usage: unheard mcp [-h]";

/// The text `unheard mcp-config --help` prints.
pub const MCP_CONFIG_HELP: &str = "\
usage: unheard mcp-config [-h] {claude-code,codex,cursor}

positional arguments:
  {claude-code,codex,cursor}

options:
  -h, --help            show this help message and exit
";

/// The usage line printed above an `mcp-config` argument error.
pub const MCP_CONFIG_USAGE: &str = "usage: unheard mcp-config [-h] {claude-code,codex,cursor}";
