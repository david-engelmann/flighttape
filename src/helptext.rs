//! Help and usage texts for the `flighttape` CLI.

pub const TOP_USAGE: &str = r##"usage: flighttape [-h] [-V]
                  {convert,convert-dir,validate,play,digest,verify,compare,rollup,slice,screen,export-html,completions,mcp,mcp-config}
                  ..."##;

pub const TOP_HELP: &str = r##"usage: flighttape [-h] [-V]
                  {convert,convert-dir,validate,play,digest,verify,compare,rollup,slice,screen,export-html,completions,mcp,mcp-config}
                  ...

positional arguments:
  {convert,convert-dir,validate,play,digest,verify,compare,rollup,slice,screen,export-html,completions,mcp,mcp-config}
    convert             convert a session file to a tape
    convert-dir         convert every session file in a directory
    validate            validate a tape file
    play                play a tape back as a timeline
    digest              print a tape's digest
    verify              check a tape against a digest
    compare             compare two tapes
    rollup              roll up every tape in a directory
    slice               cut a slice out of a tape
    screen              screen a tape for absolute paths
    export-html         export a tape as a standalone offline HTML viewer
    completions         print shell completion script
    mcp                 run local stdio MCP server
    mcp-config          print MCP client configuration snippet

options:
  -h, --help            show this help message and exit
  -V, --version         show program's version number and exit
"##;

pub fn sub_help(command: &str) -> &'static str {
    match command {
        "convert" => {
            r##"usage: flighttape convert [-h] [--harness HARNESS] [--classify-tools]
                          [-o OUTPUT]
                          source

positional arguments:
  source                path to a raw agent session file (JSONL or JSON)

options:
  -h, --help            show this help message and exit
  --harness HARNESS     session format: auto, claude-code, codex, gemini, openai-jsonl
  --classify-tools      annotate tool_call events with canonical tool_class
  -o OUTPUT, --output OUTPUT
                        write the converted tape atomically to OUTPUT
"##
        }
        "convert-dir" => {
            r##"usage: flighttape convert-dir [-h] [--harness HARNESS] [--classify-tools]
                              -o OUTPUT_DIR
                              source_dir

positional arguments:
  source_dir            directory containing .jsonl or .json session files

options:
  -h, --help            show this help message and exit
  --harness HARNESS     session format: auto, claude-code, codex, gemini, openai-jsonl
  --classify-tools      annotate tool_call events with canonical tool_class
  -o OUTPUT_DIR, --output-dir OUTPUT_DIR
                        directory to write converted tapes and summary.json
"##
        }
        "validate" => {
            r##"usage: flighttape validate [-h] tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
"##
        }
        "play" => {
            r##"usage: flighttape play [-h] tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
"##
        }
        "digest" => {
            r##"usage: flighttape digest [-h] tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
"##
        }
        "verify" => {
            r##"usage: flighttape verify [-h] tape expected

positional arguments:
  tape                  path to a tape JSON file
  expected              expected 64-character lowercase SHA-256 hex digest

options:
  -h, --help            show this help message and exit
"##
        }
        "compare" => {
            r##"usage: flighttape compare [-h] [--check] first second

positional arguments:
  first                 path to the baseline tape JSON file
  second                path to the candidate tape JSON file

options:
  -h, --help            show this help message and exit
  --check               exit 1 when outcomes or events differ
"##
        }
        "rollup" => {
            r##"usage: flighttape rollup [-h] source_dir

positional arguments:
  source_dir            directory containing .json tape files

options:
  -h, --help            show this help message and exit
"##
        }
        "slice" => {
            r##"usage: flighttape slice [-h] [--from FROM_SEQ] [--to TO_SEQ] [--kind KINDS]
                        [-o OUTPUT]
                        tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
  --from FROM_SEQ       inclusive starting event sequence number
  --to TO_SEQ           inclusive ending event sequence number
  --kind KINDS          comma-separated event kinds to retain
  -o OUTPUT, --output OUTPUT
                        write the sliced tape atomically to OUTPUT
"##
        }
        "screen" => {
            r##"usage: flighttape screen [-h] [-o OUTPUT] tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
                        write the screening report atomically to OUTPUT
"##
        }
        "export-html" => {
            r##"usage: flighttape export-html [-h] [-o OUTPUT] tape

positional arguments:
  tape                  path to a tape JSON file

options:
  -h, --help            show this help message and exit
  -o OUTPUT, --output OUTPUT
                        write the standalone offline HTML viewer to OUTPUT
"##
        }
        "completions" => {
            r##"usage: flighttape completions [-h] {bash,zsh,fish,powershell}

positional arguments:
  {bash,zsh,fish,powershell}
                        shell name

options:
  -h, --help            show this help message and exit
"##
        }
        "mcp" => {
            r##"usage: flighttape mcp [-h]

options:
  -h, --help            show this help message and exit
"##
        }
        "mcp-config" => {
            r##"usage: flighttape mcp-config [-h] {claude-code,codex,cursor,gemini}

positional arguments:
  {claude-code,codex,cursor,gemini}
                        target AI client

options:
  -h, --help            show this help message and exit
"##
        }
        _ => "",
    }
}

/// The usage block of a subcommand's help: its
/// first paragraph, the part usage errors print.
pub fn sub_usage(command: &str) -> &'static str {
    let help = sub_help(command);
    match help.find("\n\n") {
        Some(end) => &help[..end],
        None => help,
    }
}
