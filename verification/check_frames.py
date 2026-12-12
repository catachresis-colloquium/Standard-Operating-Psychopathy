#!/usr/bin/env python3
"""Check the recorded seat-frame schema against the real offline Rust export."""
import json
import pathlib
import subprocess
import sys

from jsonschema import Draft202012Validator

ROOT = pathlib.Path(__file__).resolve().parent.parent
BINARY = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "target/debug/sop-ward"
SCHEMA = json.loads((ROOT / "verification/seat-frame.schema.json").read_text())
SCRIPT = (ROOT / "crates/sop-ward/examples/dennis-recording.txt").read_text()
EXPECTED = (ROOT / "crates/sop-ward/examples/dennis-recording.frames.jsonl").read_text()

validator = Draft202012Validator(SCHEMA)
validator.check_schema(SCHEMA)
result = subprocess.run(
    [str(BINARY), "--frames", "d"],
    input=SCRIPT,
    text=True,
    capture_output=True,
    check=True,
)
if result.stdout != EXPECTED:
    raise SystemExit("Rust export differs from the checked-in seat recording")
frames = [json.loads(line) for line in result.stdout.splitlines()]
for number, frame in enumerate(frames, start=1):
    errors = list(validator.iter_errors(frame))
    if errors:
        raise SystemExit(f"frame {number} violates sop-seat-frame/1: {errors[0].message}")
if any("tick" in frame or "journal" in frame or "roots" in frame for frame in frames):
    raise SystemExit("host-only provenance in a seat recording")
print(f"seat-frame/1: {len(frames)} generated, byte-matched and schema-valid records")
