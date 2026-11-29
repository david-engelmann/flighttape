#!/usr/bin/env python3
"""Reproducible scale benchmark harness for flighttape.

Usage:
    python3 scripts/bench.py [--bin PATH] [--events 2000] [--json]
"""
import argparse
import json
import pathlib
import subprocess
import tempfile
import time


def build_raw_session(num_turns: int) -> str:
    lines = []
    for idx in range(num_turns):
        ts1 = f"2026-03-01T12:{(idx // 60) % 60:02d}:{idx % 60:02d}.000Z"
        ts2 = f"2026-03-01T12:{(idx // 60) % 60:02d}:{idx % 60:02d}.500Z"
        lines.append(json.dumps({
            "type": "assistant",
            "sessionId": "bench-session",
            "timestamp": ts1,
            "message": {
                "role": "assistant",
                "usage": {"input_tokens": 120, "output_tokens": 45},
                "content": [
                    {"type": "tool_use", "id": f"call_{idx}", "name": "Read", "input": {"file_path": f"/Users/alice/src/mod_{idx}.rs"}}
                ],
            },
        }))
        lines.append(json.dumps({
            "type": "user",
            "sessionId": "bench-session",
            "timestamp": ts2,
            "message": {
                "role": "user",
                "content": [
                    {"type": "tool_result", "tool_use_id": f"call_{idx}", "content": f"fn item_{idx}() {{}}", "is_error": False}
                ],
            },
        }))
    lines.append(json.dumps({
        "type": "assistant",
        "sessionId": "bench-session",
        "timestamp": "2026-03-01T13:59:59.000Z",
        "message": {
            "role": "assistant",
            "usage": {"input_tokens": 80, "output_tokens": 20},
            "content": [{"type": "text", "text": "Completed benchmark run."}],
        },
    }))
    return "\n".join(lines) + "\n"


def measure(cmd: list[str], runs: int = 5) -> float:
    samples = []
    for _ in range(runs):
        t0 = time.perf_counter()
        subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        samples.append((time.perf_counter() - t0) * 1000.0)
    samples.sort()
    return round(samples[len(samples) // 2], 2)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default="target/release/flighttape")
    ap.add_argument("--turns", type=int, default=1000)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    bin_path = pathlib.Path(args.bin)
    if not bin_path.exists():
        subprocess.run(["cargo", "build", "--release", "--locked"], check=True)

    with tempfile.TemporaryDirectory() as tmp:
        tdir = pathlib.Path(tmp)
        raw = tdir / "raw.jsonl"
        tape_a = tdir / "a.tape.json"
        tape_b = tdir / "b.tape.json"
        raw.write_text(build_raw_session(args.turns), encoding="utf-8")
        subprocess.run([str(bin_path), "convert", str(raw), "-o", str(tape_a)], check=True)
        subprocess.run([str(bin_path), "convert", str(raw), "-o", str(tape_b)], check=True)

        events_count = args.turns * 2 + 1
        validate_ms = measure([str(bin_path), "validate", str(tape_a)])
        results = {
            "events": events_count,
            "tape_kb": round(tape_a.stat().st_size / 1024.0, 1),
            "convert_ms": measure([str(bin_path), "convert", str(raw), "-o", str(tdir / "out.json")]),
            "validate_ms": validate_ms,
            "digest_ms": measure([str(bin_path), "digest", str(tape_a)]),
            "screen_ms": measure([str(bin_path), "screen", str(tape_a)]),
            "compare_ms": measure([str(bin_path), "compare", str(tape_a), str(tape_b)]),
            "events_per_sec_validate": round(events_count / (max(validate_ms, 0.001) / 1000.0)),
        }

    if args.json:
        print(json.dumps(results, indent=2))
    else:
        for k, v in results.items():
            print(f"{k}: {v}")


if __name__ == "__main__":
    main()
