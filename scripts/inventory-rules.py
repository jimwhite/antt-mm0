#!/usr/bin/env python3
"""Generate the rule denominator from the pinned AnTT theory index."""
import argparse
import csv
import re
import subprocess
from collections import OrderedDict
from pathlib import Path

COMMIT = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
IMPLEMENTED = {
    "T4.1": ("context; level", "none", "IsType_Type"),
    "T4.2": ("context; annotated term; level", "HasType at the universe", "IsType_of_HasType"),
    "T5.1": ("zero level", "canonical empty normal form", "RawTerm_type"),
    "J0.c1": ("empty context", "none", "cempty"),
    "J0.c2": ("term variable context", "domain type in the parent context", "cext"),
    "J9.v1": ("context; term variable", "Lookup with appropriate weakening", "HasType_var"),
    "J9.w2": ("context; raw/annotated type", "Shift1 for variables and universes", "Lookup_0; Lookup_S; Shift1_var; Shift1_type"),
    "P1.f": ("context; domain; codomain; levels", "IsType on both sides", "IsType_Pi"),
    "P1.i": ("context; fully annotated lambda", "HasType of the body under the domain", "HasType_lam"),
    "R1": ("raw Pi", "both sides classified as types", "Erase_pi; IsType_Pi"),
}


def expand(cell):
    cell = cell.strip()
    match = re.fullmatch(r"([A-Z]+\d+)\.([a-z]+)(\d+) to ([A-Z]+\d+)\.([a-z]+)(\d+)", cell)
    if match and match.group(1) == match.group(4) and match.group(2) == match.group(5):
        prefix, suffix, start, _, _, end = match.groups()
        return [f"{prefix}.{suffix}{i}" for i in range(int(start), int(end) + 1)]
    return [part.strip() for part in cell.split(",") if part.strip()]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rattle", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--implemented", action="store_true", help="mark E1 entries implemented only after end-to-end validation")
    args = parser.parse_args()
    actual = subprocess.check_output(["git", "-C", str(args.rattle), "rev-parse", "HEAD"], text=True).strip()
    if actual != COMMIT:
        raise SystemExit(f"Rattle commit {actual} does not match {COMMIT}")
    relative = "antt/docs/kernel/theory-index.md"
    lines = (args.rattle / relative).read_text().splitlines()
    rules = OrderedDict()
    for line_number, line in enumerate(lines, 1):
        if not line.startswith("|") or line.startswith("|---"):
            continue
        cells = [cell.strip() for cell in line.split("|")]
        if len(cells) < 4 or cells[1] in {"id", "rows", ""}:
            continue
        for rule in expand(cells[1]):
            # Later tables add coverage references. Keep the first definition/gloss.
            rules.setdefault(rule, (line_number, cells[2]))

    fields = ["rule_id", "document", "location", "input_sorts", "prerequisites",
              "witness_constructor", "feature_profile", "proof_theorem", "positive_test",
              "negative_test", "implementation_status", "discrepancy"]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=fields, lineterminator="\n")
        writer.writeheader()
        for rule, (line_number, gloss) in rules.items():
            selected = rule in IMPLEMENTED
            sorts, prerequisites, witness = IMPLEMENTED.get(rule, ("", "", ""))
            writer.writerow({
                "rule_id": rule,
                "document": relative,
                "location": f"line {line_number}: {gloss}",
                "input_sorts": sorts or "see pinned theory",
                "prerequisites": prerequisites or "not yet embedded",
                "witness_constructor": witness or "not yet embedded",
                "feature_profile": "e1" if selected else "outside-e1",
                "proof_theorem": witness if selected else "",
                "positive_test": "fixtures/e1" if selected else "required before support",
                "negative_test": "fixtures/e1/attacks" if selected else "required before support",
                "implementation_status": "implemented" if selected and args.implemented else ("in-progress" if selected else "planned"),
                "discrepancy": "D-001" if rule.startswith("J2.") else "",
            })
    print(f"inventoried {len(rules)} distinct rule/section IDs; {len(IMPLEMENTED)} identity-only E1 entries")


if __name__ == "__main__":
    main()
