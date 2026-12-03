# Examples

Two synthetic Claude Code session transcripts are committed here for testing and reproducible walkthroughs:

- [`session-a.jsonl`](session-a.jsonl): 5-event completed session (`readme-example-001`), whose converted `1.0` tape hashes to `a88422b41393c0f6be88b624ce7595c1615af3c8eb0af3ae3d15dda622080e79`.
- [`session-b.jsonl`](session-b.jsonl): 5-event completed companion session (`readme-example-002`), whose converted `1.0` tape hashes to `90dbaa3f361d39e19bce0c5b08781b17bfa3673692704d688f381c1cd2a94d61`.

## Try Them

From the repository root after `cargo build`:

```sh
mkdir -p /tmp/ft-demo
./target/debug/flighttape convert examples/session-a.jsonl -o /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape convert examples/session-b.jsonl -o /tmp/ft-demo/run-b.tape.json
./target/debug/flighttape validate /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape digest /tmp/ft-demo/run-a.tape.json
./target/debug/flighttape compare /tmp/ft-demo/run-a.tape.json /tmp/ft-demo/run-b.tape.json
./target/debug/flighttape rollup /tmp/ft-demo
./target/debug/flighttape screen /tmp/ft-demo/run-a.tape.json
```
