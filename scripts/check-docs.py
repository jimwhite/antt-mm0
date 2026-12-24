#!/usr/bin/env python3
"""Check project guidance without third-party dependencies."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent.parent
REQUIRED = [
    ROOT / "AGENTS.md",
    ROOT / "docs/PLAN.md",
    ROOT / "docs/TRUST_BOUNDARY.md",
    ROOT / "docs/HOWTO.md",
    ROOT / "docs/LEARNINGS.md",
    ROOT / "docs/DISCREPANCIES.md",
    ROOT / "docs/BASELINE.md",
    ROOT / "spec/REQUEST.md",
]
SKIP = {".git", ".ci", "build", "target"}
errors = []
for path in REQUIRED:
    if not path.is_file():
        errors.append(f"missing required guidance: {path.relative_to(ROOT)}")

for path in sorted(ROOT.rglob("*.md")):
    if any(part in SKIP for part in path.parts):
        continue
    text = path.read_text(encoding="utf-8")
    for target in re.findall(r"\[[^]]+\]\(([^)]+)\)", text):
        target = target.split("#", 1)[0]
        if not target or "://" in target or target.startswith(("file:", "mailto:")):
            continue
        if not (path.parent / target).exists():
            errors.append(f"{path.relative_to(ROOT)}: broken local link {target}")

plan_path = ROOT / "docs/PLAN.md"
if plan_path.is_file():
    plan = plan_path.read_text(encoding="utf-8")
    for phase in range(12):
        if f"Phase {phase} " not in plan:
            errors.append(f"docs/PLAN.md: missing Phase {phase}")

agents_path = ROOT / "AGENTS.md"
if agents_path.is_file():
    agents = agents_path.read_text(encoding="utf-8")
    for required in ["NO_PARSER", "Hashes are not identity", "Resource exhaustion is inconclusive"]:
        if required not in agents:
            errors.append(f"AGENTS.md: missing trust invariant {required!r}")

if errors:
    raise SystemExit("\n".join(errors))
print("documentation links, required guidance, and phases 0-11 verified")
