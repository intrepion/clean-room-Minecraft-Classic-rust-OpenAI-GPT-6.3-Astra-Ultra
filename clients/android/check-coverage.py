"""Require full coverage of the JVM-only save and movement helpers."""

from pathlib import Path
import sys
from xml.etree import ElementTree

reports = list(Path("app/build/reports/coverage").rglob("*.xml"))
if len(sys.argv) == 2:
    reports = [Path(sys.argv[1])]
if len(reports) != 1:
    sys.exit(f"Expected one debug unit-test JaCoCo XML report, found {reports}")

package = "io/github/intrepion/windkiln"
sources = Path("app/src/main/java") / package
required = {path.name for path in sources.glob("*.kt")} - {"GardenActivity.kt", "Native.kt"}
if not {"GardenFile.kt", "Stick.kt"} <= required:
    sys.exit("Missing JVM source files")

report = ElementTree.parse(reports[0])
found = {}
for file in report.findall(f"./package[@name='{package}']/sourcefile"):
    if file.get("name") in required:
        found[file.get("name")] = {entry.get("type"): entry.attrib for entry in file.findall("counter")}

errors = []
for name in sorted(required):
    counters = found.get(name, {})
    for key in ["LINE", "BRANCH"]:
        data = counters.get(key)
        if data is None:
            if key == "LINE" or name == "GardenFile.kt":
                errors.append(f"{name} missing {key} counters")
            continue
        hit = int(data["covered"])
        total = hit + int(data["missed"])
        print(name, key, f"{hit}/{total}")
        if total <= 0 or hit != total:
            errors.append(f"{name} incomplete {key} coverage")
if errors:
    sys.exit("\n".join(errors))
