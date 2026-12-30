#!/usr/bin/env python3
"""Markdown list of what changed between two directories of API files: api_diff.py OLD NEW"""
import json
import sys
from pathlib import Path

LIMIT = 40  # longest list of names printed in full


def names(folder: str) -> dict[str, set[str]]:
    run, proto = (json.loads(Path(folder, f"{f}-api.json").read_text("utf-8")) for f in ("runtime", "prototype"))
    out = {
        "events": {e["name"] for e in run["events"]},
        "classes": {c["name"] for c in run["classes"]},
        "class members": {f"{c['name']}.{m['name']}" for c in run["classes"] for m in c["attributes"] + c["methods"]},
        "concepts": {c["name"] for c in run["concepts"]},
        "prototypes": {p["name"] for p in proto["prototypes"]},
        "prototype types": {t["name"] for t in proto["types"]},
        "prototype properties": {
            f"{p['name']}.{f['name']}" for p in proto["prototypes"] + proto["types"] for f in p.get("properties") or []
        },
    }
    return out


def main() -> None:
    old, new = names(sys.argv[1]), names(sys.argv[2])
    for title, a, b in (("Added to the API", old, new), ("Removed from the API", new, old)):
        lines = []
        for kind in a:
            diff = b[kind] - a[kind]
            # members of a class or prototype that is itself new or gone go without saying
            whole = {n for k in a for n in b[k] - a[k] if "." not in n}
            diff = sorted(n for n in diff if n.partition(".")[0] not in whole or "." not in n)
            if not diff:
                continue
            shown = ", ".join(f"`{n}`" for n in diff[:LIMIT])
            more = f", and {len(diff) - LIMIT} more" if len(diff) > LIMIT else ""
            lines.append(f"- {len(diff)} {kind}: {shown}{more}")
        if lines:
            print(f"### {title}\n\n" + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
