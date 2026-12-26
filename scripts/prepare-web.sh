#!/usr/bin/env bash
set -euo pipefail

CONTENTS_DIR=""
WEB_DIR=""

while [ $# -gt 0 ]; do
  case "$1" in
    --contents-dir) CONTENTS_DIR="$2"; shift 2 ;;
    --web-dir)      WEB_DIR="$2"; shift 2 ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "$CONTENTS_DIR" ]; then CONTENTS_DIR="$REPO_ROOT/contents"; fi
if [ -z "$WEB_DIR" ]; then WEB_DIR="$REPO_ROOT/app/web"; fi

if [ "$CONTENTS_DIR" = "/" ]; then
  echo "Refusing to use / as the contents directory." >&2
  exit 1
fi
if ! command -v python3 >/dev/null 2>&1; then
  echo "python3 is required to validate the web directory." >&2
  exit 1
fi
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

[ -f "$CONTENTS_DIR/index.html" ] || { echo "index.html is missing from '$CONTENTS_DIR' - run first: ./scripts/sync-contents.sh" >&2; exit 1; }

rm -rf -- "$WEB_DIR"
mkdir -p "$WEB_DIR"
cp -a "$CONTENTS_DIR/." "$WEB_DIR/"

for f in index.html style.css; do
  [ -f "$WEB_DIR/$f" ] || { echo "$f is missing from app/web/ - incomplete content?" >&2; exit 1; }
done

FILE_COUNT="$(find "$WEB_DIR" -type f | wc -l | tr -d ' ')"
SIZE_MB="$(du -sm "$WEB_DIR" | cut -f1)"
echo "OK: app/web/ ready ($FILE_COUNT files, ${SIZE_MB} MB) - embedded into the binary at build time"

bash "$REPO_ROOT/scripts/apply-app-changes.sh" --web-dir "$WEB_DIR"
