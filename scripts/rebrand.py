#!/usr/bin/env python3
"""Turns Prism's name and identity into Tributary's, in place.

Running it twice changes nothing more. To take in a new Prism release, run it on a branch of the
upstream code first and merge that branch: the two sides then differ only where the code does.

    git switch -c upstream-rebranded upstream/main
    python scripts/rebrand.py && git commit -am "Rebrand upstream"
    git switch main && git merge upstream-rebranded

Left alone on purpose: the crates' names (`prism-core`, ...), storage keys, CSS classes and what
goes over the wire (`"app":"prism"`, the `prism` field of Tributary Send), so merges stay small and
sharing files with Prism keeps working; and the copyright notice and credits.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP_ID = "io.github.shivarya.tributary"
CHROME_ID = "aaofnbphacmpkokjnmdmkodggbgnibnp"
FIREFOX_ID = "tributary@shivarya.github.io"
UPDATE_KEY = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEYzOEQwODM2MUE2MDE2OEUKUldTT0ZtQWFOZ2lOOHh2Y0RNU0RsMW0vTmp1UGhMZno3Z21icWVpOGVuZFJxdGtFaHNQamdTNHkK"

DIRS = ("app/", "crates/", "extension/", "packaging/", "scripts/", "docs/guide/", ".github/", "fuzz/")
FILES = ("Cargo.toml", "BUILD.md", "docs/BUILD_MACOS.md", "docs/design-system.md", "ARCHITECTURE.md", "CONTRIBUTING.md", ".gitignore")
SKIP = ("scripts/rebrand.py", "package-lock.json", "Cargo.lock", "public-key.txt")
TEXT = {
    ".rs", ".ts", ".tsx", ".js", ".mjs", ".json", ".html", ".css", ".toml", ".md", ".txt", ".py",
    ".sh", ".ps1", ".nsh", ".wxs", ".yml", ".yaml", ".plist", ".desktop", ".xml", ".svg", "",
}

LITERAL = [
    ("FortoGraphy/prism-updates/main/announcements.json", "shivarya/tributary/main/announcements.json"),
    ("FortoGraphy/prism-updates", "shivarya/tributary"),
    ("FortoGraphy/prism-download-manager", "shivarya/tributary"),
    ("https://prismdl.site", "https://example.com"),
    ("prismdl.site/demo/", "a web page"),
    ("mmcdeiglkbfbicdjboocmhehodogilfl", CHROME_ID),
    ("prism@prismdl.site", FIREFOX_ID),
    ("dev.prism.manager", APP_ID),
    ("dev.prism.host", APP_ID + ".host"),
    ("CARGO_BIN_EXE_prism-native-host", "CARGO_BIN_EXE_tributary-native-host"),
    ("data-prism-", "data-tributary-"),
    (".prismpart", ".tribpart"),
    ("prism.desktop", "tributary.desktop"),
    ("prism.exe", "tributary.exe"),
    ("prism(.exe)", "tributary(.exe)"),
    ("prism.db", "tributary.db"),
    ("usr/bin/prism", "usr/bin/tributary"),
    ("XDG_DATA_HOME/prism", "XDG_DATA_HOME/tributary"),
    (".local/share/prism", ".local/share/tributary"),
    ("`prism`, so", "`tributary`, so"),
    ("MacOS/prism ", "MacOS/tributary "),
    ("Exec=prism", "Exec=tributary"),
    ('base.join("prism")', 'base.join("tributary")'),
    ('PathBuf::from(x).join("prism")', 'PathBuf::from(x).join("tributary")'),
    ('.join("share").join("prism")', '.join("share").join("tributary")'),
    ('PathBuf::from("/data/prism")', 'PathBuf::from("/data/tributary")'),
    ('APP_BINARY_NAME: &str = "prism"', 'APP_BINARY_NAME: &str = "tributary"'),
    ('default-run = "prism"', 'default-run = "tributary"'),
    ('[[bin]]\nname = "prism"\n', '[[bin]]\nname = "tributary"\n'),
    ('[[bin]]\nname = "prism-native-host"\n', '[[bin]]\nname = "tributary-native-host"\n'),
    ('"mainBinaryName": "prism"', '"mainBinaryName": "tributary"'),
    ('.filename_prefix("prism")', '.filename_prefix("tributary")'),
    ('std::iter::once("prism")', 'std::iter::once("tributary")'),
    ('Popen(["prism"', 'Popen(["tributary"'),
    ("/tmp/prism-smoke", "/tmp/tributary-smoke"),
    ('{"name": "prism", "title"', '{"name": "tributary", "title"'),
    ('["serverInfo"]["name"], "prism"', '["serverInfo"]["name"], "tributary"'),
    ('    "prism": {', '    "tributary": {'),
    ("claude mcp add prism ", "claude mcp add tributary "),
    ("apt remove prism`", "apt remove tributary`"),
    ("dnf remove prism`", "dnf remove tributary`"),
    ("<repo> prism && cd prism", "<repo> tributary && cd tributary"),
    ("prism-downloads-", "tributary-downloads-"),
    ("prism-settings-", "tributary-settings-"),
    ("prism-diagnostics-", "tributary-diagnostics-"),
    ("prism-firefox.zip", "tributary-firefox.zip"),
    ("prism-chromium.zip", "tributary-chromium.zip"),
    ("`prism-${", "`tributary-${"),
    ("build/prism-", "build/tributary-"),
    ("Prism_", "Tributary_"),
    ("user-agent: prism/", "user-agent: tributary/"),
    ("x-prism-", "x-tributary-"),
]

# The helper's program, but not its crate.
HOST = re.compile(
    r'(?<!crates/)(?<!\.\./)(?<!-p )(?<!"-p", ")(?<!^name = ")(?<!-p", ")prism-native-host(?!( =|/src|/tests|`\]))', re.M
)
# Endings other languages add to the name.
TURKISH = {"i": "yi", "in": "nin", "e": "ye", "inkiler": "ninkiler"}


def rebrand(text: str) -> str:
    keep = []

    def hide(m: re.Match) -> str:
        keep.append(m[0])
        return f"\0{len(keep) - 1}\0"

    # The About page's link to the original project.
    text = re.sub(r"^export const UPSTREAM_URL = .*$", hide, text, flags=re.M)
    for a, b in LITERAL:
        text = text.replace(a, b)
    text = re.sub(r'("pubkey": ")[^"]*"', rf'\g<1>{UPDATE_KEY}"', text)
    text = re.sub(r"^.*(Jan Sechovec|FortoGraphy|based on Prism|Baserat på Prism).*$", hide, text, flags=re.M)
    text = HOST.sub("tributary-native-host", text)
    text = re.sub(r"\bPrism(['’])(inkiler|in|i|e)\b(?=[^\w])", lambda m: f"Tributary{m[1]}{TURKISH[m[2]]}", text)
    text = re.sub(r"\bPrisms\b", "Tributary apps", text)
    text = re.sub(r"\bPrism(u|em|y)\b", "Tributary", text)
    text = re.sub(r"\bPrism\b", "Tributary", text)
    text = re.sub(r"\bPRISM_(?!E\b)", "TRIBUTARY_", text)
    return re.sub(r"\0(\d+)\0", lambda m: keep[int(m[1])], text)


def main() -> int:
    names = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True).stdout
    changed = 0
    for name in names.decode().split("\0"):
        if not name or name.endswith(SKIP) or not (name.startswith(DIRS) or name in FILES):
            continue
        path = ROOT / name
        if path.suffix.lower() not in TEXT or not path.is_file():
            continue
        raw = path.read_bytes()
        try:
            old = raw.decode("utf-8")
        except UnicodeDecodeError:
            continue
        new = rebrand(old)
        if new != old:
            changed += 1
            if "--check" not in sys.argv:
                path.write_bytes(new.encode("utf-8"))
    print(f"{changed} files {'would change' if '--check' in sys.argv else 'changed'}")
    return 1 if changed and "--check" in sys.argv else 0


if __name__ == "__main__":
    sys.exit(main())
