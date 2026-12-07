#!/usr/bin/env bash
set -euo pipefail

WEB_DIR=""

while [ $# -gt 0 ]; do
  case "$1" in
    --web-dir) WEB_DIR="$2"; shift 2 ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ -z "$WEB_DIR" ] && WEB_DIR="$REPO_ROOT/app/web"

[ -d "$WEB_DIR" ] || { echo "Web dir is missing: '$WEB_DIR' - run first: ./scripts/prepare-web.sh" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "python3 is required to apply app changes." >&2; exit 1; }

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "ui", "navbar.html")
if not os.path.isfile(path):
    print("(skipped) ui/navbar.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'<a\b[^>]*href="/pages/app(?:\.html)?"[^>]*>.*?</a\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)
new = re.sub(r"\n[ \t]*\n([ \t]*</div>)", r"\n\1", new)

if new == raw:
    print("navbar: no App link found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("navbar: App link removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "ui", "footer.html")
if not os.path.isfile(path):
    print("(skipped) ui/footer.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'[ \t]*<div\b[^>]*class="footer-links"[^>]*>.*?</div\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)
new = re.sub(r"\n[ \t]*\n([ \t]*</div>)", r"\n\1", new)

if new == raw:
    print("footer: no footer links found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("footer: footer links removed, copyright kept.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "ui", "navbar.html")
if not os.path.isfile(path):
    print("(skipped) ui/navbar.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'<a\b[^>]*class="nav-edition"[^>]*>.*?</a\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)
new = re.sub(r"\n[ \t]*\n([ \t]*</div>)", r"\n\1", new)

if new == raw:
    print("navbar: no edition label found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("navbar: edition label removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "index.html")
if not os.path.isfile(path):
    print("(skipped) index.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'[ \t]*<div\b[^>]*class="maintenance-banner"[^>]*>.*?</div\s*>\n?',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("index: no maintenance banner found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("index: maintenance banner removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "new-year-countdown", "new-year-countdown.html")
if not os.path.isfile(path):
    print("(skipped) tools/new-year-countdown/new-year-countdown.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<section class="ny-info">.*?</section>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("new-year: info section not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("new-year: 'How the New Year countdown works' section removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "new-year-countdown", "new-year-countdown.html")
if not os.path.isfile(path):
    print("(skipped) tools/new-year-countdown/new-year-countdown.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<p\b[^>]*id="ny-live-answer"[^>]*>.*?</p\s*>\n?',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)
new = re.sub(
    r'\s*<p\b[^>]*class="[^"]*\bny-lede\b[^"]*"[^>]*>.*?</p\s*>\n?',
    "",
    new,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("new-year: lede card not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("new-year: lede card removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "index.html")
if not os.path.isfile(path):
    print("(skipped) index.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<script>\s*// Seasonal highlight:.*?</script>\s*',
    "\n",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("index: no seasonal highlight script found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("index: seasonal highlight script removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "index.html")
if not os.path.isfile(path):
    print("(skipped) index.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<style>\s*html\[data-season="new-year"\].*?</style>\s*',
    "\n",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("index: no seasonal style block found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("index: seasonal style block removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "index.html")
if not os.path.isfile(path):
    print("(skipped) index.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(r'\s*data-seasonal="new-year"', "", raw)

if new == raw:
    print("index: no seasonal card marker found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("index: seasonal card marker removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "ui", "include.js")
if not os.path.isfile(path):
    print("(skipped) ui/include.js not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

# Drop the tool catalog, suggestion mapping and renderer, from the
# "Suggestions" comment up to the main includeHTML() function.
new = re.sub(
    r'// Tool metadata used by the "Suggestions" panel.*?(?=\nasync function includeHTML\()',
    "",
    raw,
    flags=re.DOTALL,
)
# Drop the call that injects the Suggestions panel on every tool page.
new = re.sub(r'\n[ \t]*renderToolSuggestions\(\);\n', "", new)

if new == raw:
    print("include.js: no Suggestions panel found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("include.js: Suggestions cards removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "style.css")
if not os.path.isfile(path):
    print("(skipped) style.css not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

marker = "/* Suggestions panel shown at the bottom of every tool page. */"
start = raw.find(marker)
if start == -1:
    print("style.css: no Suggestions styles found, nothing to do.")
    raise SystemExit(0)

def block_end(text, open_brace):
    depth = 0
    for i in range(open_brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    return None

# Walk the consecutive top-level rules for the Suggestions panel (selectors
# plus their media queries) until another unrelated rule starts.
pos = start
end = start
while True:
    ws = pos
    while ws < len(raw) and raw[ws] in " \t\r\n":
        ws += 1
    if ws >= len(raw):
        break

    open_brace = raw.find("{", ws)
    if open_brace == -1:
        break

    close = block_end(raw, open_brace)
    if close is None:
        break

    prelude = raw[ws:open_brace].lower()
    block = raw[ws:close]
    is_suggestion = "suggestion" in prelude or (
        prelude.lstrip().startswith("@media") and "suggestion" in block
    )
    if not is_suggestion:
        break

    end = close
    pos = close

before = raw[:start].rstrip()
after = raw[end:].lstrip()
new = before + ("\n\n" + after if after else "\n")

if new == raw:
    print("style.css: no Suggestions styles found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("style.css: Suggestions styles removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "note", "note.html")
if not os.path.isfile(path):
    print("(skipped) tools/note/note.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

match = re.search(r'[ \t]*<div\b[^>]*\bid="storage-modal"[^>]*>', raw, re.IGNORECASE)
if not match:
    print("note: no data-loss warning modal found, nothing to do.")
    raise SystemExit(0)

# Walk to the matching closing tag so the sibling modals stay intact.
depth = 0
end = -1
for tag in re.finditer(r'</?div\b[^>]*>', raw[match.start():], re.IGNORECASE):
    if tag.group(0).startswith("</"):
        depth -= 1
        if depth == 0:
            end = match.start() + tag.end()
            break
    else:
        depth += 1

if end == -1:
    print("note: malformed data-loss warning modal, nothing to do.")
    raise SystemExit(0)

# Swallow the blank line that followed the removed modal, if any.
if raw[end:end + 2] == "\n\n":
    end += 2
new = raw[:match.start()] + raw[end:]

if new == raw:
    print("note: no data-loss warning modal found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("note: data-loss warning modal removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "note", "note.js")
if not os.path.isfile(path):
    print("(skipped) tools/note/note.js not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\nfunction setupStorageModal\(\) \{.*?\n\}\n',
    "\n",
    raw,
    flags=re.DOTALL,
)
new = re.sub(r'\n[ \t]*setupStorageModal\(\);\n', "\n", new)
new = re.sub(r'\n[ \t]*storageModal: document\.getElementById\("storage-modal"\),', "", new)
new = re.sub(r'\n[ \t]*modalCloseBtn: document\.getElementById\("modal-close-btn"\),', "", new)
new = re.sub(r'\n[ \t]*dontShowCheckbox: document\.getElementById\("modal-dont-show"\),', "", new)

if new == raw:
    print("note.js: no data-loss warning modal logic found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("note.js: data-loss warning modal logic removed.")
PYEOF

echo "OK: app changes applied"
