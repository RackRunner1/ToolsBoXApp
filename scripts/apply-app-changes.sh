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
if [ -z "$WEB_DIR" ]; then WEB_DIR="$REPO_ROOT/app/web"; fi

command -v python3 >/dev/null 2>&1 || { echo "python3 is required to apply app changes." >&2; exit 1; }

WEB_DIR="$(python3 - "$REPO_ROOT" "$WEB_DIR" <<'PYEOF'
import os
import sys

repo_root = os.path.realpath(os.path.abspath(sys.argv[1]))
web_dir = os.path.realpath(os.path.abspath(sys.argv[2]))

def is_inside(child, parent):
    child_n = os.path.normcase(child)
    parent_n = os.path.normcase(parent)
    try:
        return os.path.commonpath([child_n, parent_n]) == parent_n
    except ValueError:
        return False

if web_dir == repo_root or not is_inside(web_dir, repo_root):
    print(f"Refusing to use a web directory outside the repository: {web_dir}", file=sys.stderr)
    sys.exit(1)
if web_dir == "/" or web_dir == os.path.abspath(os.sep):
    print(f"Refusing to use an unsafe web directory: {web_dir}", file=sys.stderr)
    sys.exit(1)
print(web_dir)
PYEOF
)"
# Git Bash/MSYS reports POSIX paths while native Python resolves Windows paths;
# convert back so the rest of the script uses shell-friendly paths.
if command -v cygpath >/dev/null 2>&1; then
  WEB_DIR="$(cygpath -u "$WEB_DIR")"
fi

[ -d "$WEB_DIR" ] || { echo "Web dir is missing: '$WEB_DIR' - run first: ./scripts/prepare-web.sh" >&2; exit 1; }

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
import glob
import os
import re

ny_dir = os.path.join(os.environ["WEB_DIR"], "tools", "new-year-countdown")
paths = sorted(glob.glob(os.path.join(ny_dir, "new-year-countdown*.html")))
if not paths:
    print("(skipped) tools/new-year-countdown/new-year-countdown*.html not found in the web copy.")
    raise SystemExit(0)

removed_any = False
for path in paths:
    with open(path, encoding="utf-8") as f:
        raw = f.read()

    new = raw
    for cls in ("ny-summary", "ny-metrics-section", "ny-info"):
        new = re.sub(
            rf'\s*<section class="{cls}"[^>]*>.*?</section>',
            "",
            new,
            flags=re.IGNORECASE | re.DOTALL,
        )
    new = re.sub(
        r'\s*<div\b[^>]*class="[^"]*\bny-actions\b[^"]*"[^>]*>.*?</div\s*>',
        "",
        new,
        flags=re.IGNORECASE | re.DOTALL,
    )

    if new == raw:
        continue

    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    removed_any = True
    print(f"new-year: SEO content cards removed from {os.path.basename(path)}.")

if not removed_any:
    print("new-year: SEO content cards not found, nothing to do.")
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

path = os.path.join(os.environ["WEB_DIR"], "tools", "blur", "blur.html")
if not os.path.isfile(path):
    print("(skipped) tools/blur/blur.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<section\b[^>]*class="[^"]*\bblur-info-wrap\b[^"]*"[^>]*>.*?</section\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("blur: SEO content card not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("blur: SEO content card removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "calculator", "calculator.html")
if not os.path.isfile(path):
    print("(skipped) tools/calculator/calculator.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

match = re.search(
    r'\s*<div\b[^>]*class="[^"]*\bcalc-info-wrap\b[^"]*"[^>]*>',
    raw,
    re.IGNORECASE,
)
if not match:
    print("calculator: SEO content card not found, nothing to do.")
    raise SystemExit(0)

# Walk to the matching closing tag so the nested FAQ stays inside the removal.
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
    print("calculator: malformed SEO content card, nothing to do.")
    raise SystemExit(0)

new = raw[:match.start()] + raw[end:]

if new == raw:
    print("calculator: SEO content card not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("calculator: SEO content card removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "timer", "timer.html")
if not os.path.isfile(path):
    print("(skipped) tools/timer/timer.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<section\b[^>]*class="[^"]*\btimer-info-wrap\b[^"]*"[^>]*>.*?</section\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("timer: SEO content card not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("timer: SEO content card removed.")
PYEOF

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "tools", "stopwatch", "stopwatch.html")
if not os.path.isfile(path):
    print("(skipped) tools/stopwatch/stopwatch.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

new = re.sub(
    r'\s*<section\b[^>]*class="[^"]*\bstopwatch-info-wrap\b[^"]*"[^>]*>.*?</section\s*>',
    "",
    raw,
    flags=re.IGNORECASE | re.DOTALL,
)

if new == raw:
    print("stopwatch: SEO content card not found, nothing to do.")
else:
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(new)
    print("stopwatch: SEO content card removed.")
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

def remove_declaration(text, needle):
    """Remove a JS function/const declaration (and its doc comment) by name."""
    pattern = re.compile(
        r'(?:^[ \t]*//[^\n]*\r?\n)*' + re.escape(needle), re.MULTILINE
    )
    match = pattern.search(text)
    if not match:
        return text

    brace = text.find("{", match.end())
    if brace == -1:
        return text

    depth = 0
    end = -1
    for i in range(brace, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if end == -1:
        return text

    # Swallow the rest of the line so the removal leaves clean spacing.
    line_end = text.find("\n", end)
    if line_end != -1:
        end = line_end + 1

    new = text[: match.start()] + text[end:]
    return re.sub(r"\n{3,}", "\n\n", new)

new = raw
legacy_layout = False

# Legacy layout (fixed catalog + suggestion tables living in include.js).
legacy = re.sub(
    r'// Tool metadata used by the "Suggestions" panel.*?(?=\nasync function includeHTML\()',
    "",
    new,
    flags=re.DOTALL,
)
if legacy != new:
    new = legacy
    legacy_layout = True
else:
    # Catalog-based layout: the catalog loader stays because the navbar
    # search also uses it, only the suggestion metadata and renderer go away.
    for declaration in (
        "function renderToolSuggestions",
        "function getCurrentTool",
        "const TOOL_LAYOUTS",
    ):
        new = remove_declaration(new, declaration)

# Drop the call (and its leading comment) that injects the panel.
new = re.sub(
    r'(?:^[ \t]*//[^\n]*\r?\n)*^[ \t]*renderToolSuggestions\([^;]*\);[ \t]*\r?\n',
    "",
    new,
    flags=re.MULTILINE,
)

if not legacy_layout:
    new = new.replace(
        '// same promise is reused by the navbar search and the "Suggestions" panel so\n'
        "// the file is fetched once per page.",
        "// same promise is reused by the navbar search so the file is fetched once\n"
        "// per page.",
    )
    # The local catalog promise was only kept alive by renderToolSuggestions().
    new = re.sub(
        r'^[ \t]*const catalogPromise = loadToolCatalog\(\);\r?\n\r?\n',
        "",
        new,
        flags=re.MULTILINE,
    )

if re.search(r"renderToolSuggestions\s*\(|suggestions-panel", new):
    raise SystemExit(
        "include.js: the Suggestions panel could not be removed automatically. "
        "Update scripts/apply-app-changes.sh for the new source layout."
    )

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

WEB_DIR="$WEB_DIR" python3 - <<'PYEOF'
import os
import re

path = os.path.join(os.environ["WEB_DIR"], "ui", "up-page.html")
if not os.path.isfile(path):
    print("(skipped) ui/up-page.html not found in the web copy.")
    raise SystemExit(0)

with open(path, encoding="utf-8") as f:
    raw = f.read()

# The desktop CSP forbids inline scripts. Move the back-to-top script into an
# external file served from 'self' and reference it from up-page.html.
pattern = re.compile(r'([ \t]*)<script>\s*(.*?)\s*</script>[ \t]*\r?\n?', re.IGNORECASE | re.DOTALL)
match = pattern.search(raw)
if not match:
    print("up-page: no inline script found, nothing to do.")
    raise SystemExit(0)

script_body = match.group(2).strip()
if not script_body:
    raise SystemExit("up-page: inline script is empty, refusing to remove it.")

js_path = os.path.join(os.environ["WEB_DIR"], "ui", "up-page.js")
with open(js_path, "w", encoding="utf-8", newline="") as f:
    f.write(script_body + "\n")

indent = match.group(1)
new = raw[:match.start()] + indent + '<script src="/ui/up-page.js"></script>\n' + raw[match.end():]

remaining = re.search(r'<script(?![^>]*\bsrc=)[^>]*>', new, re.IGNORECASE)
if remaining:
    raise SystemExit("up-page: an inline script remains after extraction.")

with open(path, "w", encoding="utf-8", newline="") as f:
    f.write(new)
print("up-page: inline script moved to ui/up-page.js.")
PYEOF

echo "OK: app changes applied"
