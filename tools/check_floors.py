"""Check proposed baselines against the target branch of a pull request."""
import json
from pathlib import Path
import subprocess
import sys

from coverage_gate import compare


def check(base, proposed):
    return compare(base, json.loads(proposed) if proposed else {})


if __name__ == "__main__":
    ref = sys.argv[1]
    files = subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", ref, "--", "tools/coverage/"], text=True)
    for name in files.splitlines():
        base = json.loads(subprocess.check_output(["git", "show", f"{ref}:{name}"]))
        path = Path(name)
        errors = check(base, path.read_text() if path.is_file() else None)
        if errors:
            raise SystemExit("\n".join(errors))
