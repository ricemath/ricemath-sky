"""Merge new report lines into the sverif report by line key."""

from pathlib import Path

report = Path("docs/sverif/report.md")
new = {}
for line in Path("docs/sverif/new_lines.txt").read_text().splitlines():
    new[line.split(":")[0]] = line
lines = report.read_text().split("\n")
report.write_text("\n".join(new.get(x.split(":")[0], x) for x in lines))
