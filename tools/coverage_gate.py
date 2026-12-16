"""Compare exact coverage fractions per component, independent of workspace size."""
import argparse
import json
from pathlib import Path


def compare(base, head):
    errors = []
    for name, metrics in base.items():
        for metric, (before, total) in metrics.items():
            label = f"{name}.{metric}"
            if metric not in head.get(name, {}):
                errors.append(f"{label} missing")
                continue
            after, count = head[name][metric]
            if total and (not count or after * total < before * count):
                errors.append(f"{label} fell from {before}/{total} to {after}/{count}")
    return errors


def summarize(raw, root, components, metric):
    totals = {}
    for group in raw["data"]:
        for file in group["files"]:
            for component in components:
                if not Path(file["filename"]).resolve().is_relative_to((Path(root) / component / "src").resolve()):
                    continue
                entry = file["summary"][metric]
                values = totals.setdefault(component, {metric: [0, 0]})[metric]
                values[0] += entry["covered"]
                values[1] += entry["count"]
    return totals


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("report", type=Path)
    parser.add_argument("--metric", required=True, choices=["lines", "branches"])
    parser.add_argument("--root", default=Path.cwd(), type=Path)
    args = parser.parse_args()
    base = json.loads(args.baseline.read_text())
    if not base or any(args.metric not in metrics for metrics in base.values()):
        raise SystemExit("Every component needs an explicit coverage baseline")
    previous = {k: {args.metric: v[args.metric]} for k, v in base.items()}
    data = summarize(json.loads(args.report.read_text()), args.root, base, args.metric)
    print(json.dumps(data, indent=2))
    errors = compare(previous, data)
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    main()
