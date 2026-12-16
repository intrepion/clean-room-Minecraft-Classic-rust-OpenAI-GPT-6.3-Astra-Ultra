"""Validate SwiftPM's LLVM coverage export, including every file in Logic."""

import json
from pathlib import Path
import sys

files = {Path(entry["filename"]).resolve(): entry["summary"]
         for data in json.loads(Path(sys.argv[1]).read_text())["data"]
         for entry in data["files"]}
required = {file.resolve() for file in Path("Logic").rglob("*.swift")}
if not required:
    sys.exit("Missing Swift sources")
errors = []
for source in sorted(required):
    summary = files.get(source, {})
    for key in ["lines", "branches"]:
        count = summary.get(key, {}).get("count", 0)
        if key == "branches" and count == 0:
            print(source.name, "branch counters unavailable")
            continue
        hit = summary.get(key, {}).get("covered", 0)
        print(source.name, key, f"{hit}/{count}")
        if not count or hit != count:
            errors.append(f"{source.name} missing or incomplete {key} coverage")
if errors:
    sys.exit("\n".join(errors))
