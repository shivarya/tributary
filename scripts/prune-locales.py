#!/usr/bin/env python3
"""Removes from app/src/locales the texts the app's code no longer uses (what i18n.test.tsx reports)."""

import json
import re
from pathlib import Path

SRC = Path(__file__).resolve().parent.parent / "app" / "src"
CALL = re.compile(r"""\b(?:t|tr|tk)\(\s*(?:"((?:\\.|[^"\\])*)"|'((?:\\.|[^'\\])*)'|`((?:\\.|[^`\\$])*)`)""")

used = set()
for path in SRC.rglob("*.ts*"):
    if ".test." in path.name or path.name == "mock.ts":
        continue
    for m in CALL.finditer(path.read_text(encoding="utf-8")):
        used.add(json.loads(f'"{m[1]}"') if m[1] is not None else re.sub(r"\\(.)", r"\1", m[2] or m[3] or ""))

for path in sorted((SRC / "locales").glob("*.json")):
    old = json.loads(path.read_text(encoding="utf-8"))
    new = {k: v for k, v in old.items() if k in used}
    if len(new) != len(old):
        path.write_bytes((json.dumps(new, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))
        print(f"{path.name}: {len(old) - len(new)} removed")
