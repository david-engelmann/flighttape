# Interactive WASM Tape Studio & 100-Run Flight Tape Deck

Try the production Rust `flighttape` multi-harness converter, validator, Canonical Form 1 digest engine, path leak screener, pairwise diff, provenance-linked slicer, and offline HTML exporter directly in browser memory with zero backend calls:

- **100-Run Public Flight Tape Deck**: <https://david-engelmann.github.io/flighttape/deck/> (4 real public-OSS sessions from `codehubbers/mesh` + 96 multi-harness benchmark runs across Claude Code, Codex, Gemini, and OpenAI JSONL, all audited in CI and live-verified in WASM with `?tape=` and `?compare=` permalinks and drag-and-drop local session loading)
- **WASM Tape Studio & Tamper Lab**: <https://david-engelmann.github.io/flighttape/playground/>
- Source crate: [`playground/`](https://github.com/david-engelmann/flighttape/tree/main/playground) (`flighttape-playground`, compiled to `wasm32-unknown-unknown` via `wasm-pack`)

## What You Can Test

1. **Five built-in scenarios**:
   - **1. Convert & Redact**: converts a live session transcript carrying `/Users/alice/infra/secrets/prod.env` into a redacted `1.0` bundle, shows `run.redacted_values`, runs `screen`, and renders the timeline.
   - **2. Compare Two Runs**: computes exact Canonical Form 1 digests, outcome changes, measure deltas, and changed event sequences across two runs.
   - **3. Tamper & Verify**: pins an expected SHA-256 digest and demonstrates how a 1-byte edit fails `flighttape verify` immediately.
   - **4. Path Leak Audit**: injects unredacted POSIX paths (`/etc/passwd`, `/home/ops/.ssh/id_rsa`, `/var/log/agent/runtime.log`) and shows `screen` pinpointing exact JSON paths without echoing raw strings.
   - **5. Slice with Provenance**: interactively filters `--from`, `--to`, and `--kind`, producing a renumbered `1.0` tape carrying `run.slice_of.digest`.
2. **One-click actions**:
   - **100-Run Tape Deck**: browse, filter, verify, diff, tamper, and export 100 audited runs directly in browser memory.
   - **Export HTML**: download a standalone zero-network offline HTML viewer for any open tape.
   - **Tamper 1 Byte**: mutates one field in place without updating the expected digest.
   - **Inject Path Leak**: injects a raw POSIX path and switches to the `Screen Audit` tab.
3. **Local build**:

```sh
wasm-pack build playground --target web --out-dir web/pkg --release
python3 -m http.server --directory playground/web 8080
```
