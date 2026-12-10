# Flighttape Frequently Asked Questions

### Does `flighttape` upload transcripts anywhere?
Never. `flighttape` has zero network dependencies (`sha2` is its sole crate dependency) and performs strictly local filesystem, standard-stream I/O, or browser in-memory WASM execution.

### Does `flighttape screen` catch API keys or bearer tokens?
No, by design. `convert` redacts multi-segment POSIX filesystem paths down to their final component (basename), and `screen` checks the string leaves and object keys inside `message.text`, `tool_result.content`, and `tool_call.input` for residual filesystem paths (`paths_found`). Run a dedicated secret scanner alongside `flighttape screen` before sharing tapes from environments that handle credentials.

### Which files does `flighttape rollup` inspect in a directory?
`rollup` inspects top-level `.json` entries in the target directory (ignoring non-`.json` files such as `.jsonl` or `.txt`). Any `.json` file that is not a valid `1.0` flight tape (for example `summary.json` written by `convert-dir`) is reported in `excluded[]` and causes `rollup` to exit `1` so automated pipelines never silently skip non-tape JSON files.

### Which commands enforce atomic sibling writes and input preservation on `-o`?
All output-writing commands (`convert -o`, `convert-dir -o`, `slice -o`, `screen -o`, and MCP `convert_session`) check for path/hardlink aliasing against their input file and write atomically through an exclusive sibling temporary file (`0600` mode on Unix) before renaming onto the target path.
