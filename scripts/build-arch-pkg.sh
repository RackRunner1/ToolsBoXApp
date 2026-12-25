#!/usr/bin/env bash
set -euo pipefail

VERSION=""
DEB=""
OUT_DIR=""
PKGREL="1"

while [ $# -gt 0 ]; do
  case "$1" in
    --deb) DEB="$2"; shift 2 ;;
    --out-dir) OUT_DIR="$2"; shift 2 ;;
    --pkgrel) PKGREL="$2"; shift 2 ;;
    -h|--help)
      echo "Usage: $(basename "$0") <version> [--deb PATH] [--out-dir DIR] [--pkgrel N]"
      exit 0
      ;;
    -*)
      echo "Unknown argument: $1" >&2
      echo "Usage: $(basename "$0") <version> [--deb PATH] [--out-dir DIR] [--pkgrel N]" >&2
      exit 2
      ;;
    *)
      if [ -n "$VERSION" ]; then
        echo "Unexpected argument: $1" >&2
        exit 2
      fi
      VERSION="$1"
      shift
      ;;
  esac
done

[ -n "$VERSION" ] || { echo "Missing <version> (e.g. 2026.10.16)." >&2; exit 2; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ -z "$DEB" ] && DEB="$(ls -t "$REPO_ROOT"/app/src-tauri/target/release/bundle/deb/*.deb 2>/dev/null | head -n 1)"
[ -z "$OUT_DIR" ] && OUT_DIR="$REPO_ROOT/artifacts"

[ -n "$DEB" ] && [ -f "$DEB" ] || { echo "No .deb found ('$DEB'). Build it first: npm run build in app/." >&2; exit 1; }
command -v dpkg-deb >/dev/null 2>&1 || { echo "dpkg-deb is required but not installed." >&2; exit 1; }
command -v zstd >/dev/null 2>&1 || { echo "zstd is required but not installed (sudo apt install zstd / sudo pacman -S zstd)." >&2; exit 1; }

PKGNAME="toolsboxapp"
ARCH="x86_64"
PKGFILE="${PKGNAME}-${VERSION}-${PKGREL}-${ARCH}.pkg.tar.zst"

STAGING="$(mktemp -d "${TMPDIR:-/tmp}/arch-pkg-XXXXXX")"
PKG_LIST="$(mktemp "${TMPDIR:-/tmp}/arch-pkg-list-XXXXXX")"
trap 'rm -rf "$STAGING" "$PKG_LIST"' EXIT

dpkg-deb --fsys-tarfile "$DEB" | tar -x -C "$STAGING"
[ -x "$STAGING/usr/bin/toolsboxapp" ] || { echo "toolsboxapp binary missing from the .deb payload." >&2; exit 1; }
[ -x "$STAGING/usr/bin/tbxa" ] || { echo "tbxa missing from the .deb payload." >&2; exit 1; }
[ -x "$STAGING/usr/bin/tbxm" ] || { echo "tbxm missing from the .deb payload." >&2; exit 1; }

mkdir -p "$STAGING/usr/share/licenses/$PKGNAME"
cp "$REPO_ROOT/LICENSE" "$STAGING/usr/share/licenses/$PKGNAME/LICENSE"

SIZE="$(du -sb "$STAGING/usr" | cut -f1)"
BUILD_DATE="$(date +%s)"

cat > "$STAGING/.PKGINFO" <<EOF
pkgname = $PKGNAME
pkgver = $VERSION-$PKGREL
pkgdesc = Desktop toolbox (ToolsBoXMachine content)
url = https://github.com/RackRunner1/ToolsBoXApp
builddate = $BUILD_DATE
packager = ToolsBoXApp CI
size = $SIZE
arch = $ARCH
license = Unlicense
depend = curl
depend = gtk3
depend = libsoup3
depend = webkit2gtk-4.1
EOF

mkdir -p "$OUT_DIR"

mapfile -t TOPS < <(cd "$STAGING" && ls -A | grep -v '^\.PKGINFO$')
tar --owner=0 --group=0 --numeric-owner \
  -I 'zstd -19 -T0 -q' \
  -cf "$OUT_DIR/$PKGFILE" -C "$STAGING" .PKGINFO "${TOPS[@]}"

echo "Built: $OUT_DIR/$PKGFILE"
tar -I unzstd -tf "$OUT_DIR/$PKGFILE" | tee "$PKG_LIST"
grep -q '^\.PKGINFO$' "$PKG_LIST" || { echo ".PKGINFO missing from the Arch package!" >&2; exit 1; }
grep -q 'usr/bin/tbxa$' "$PKG_LIST" || { echo "tbxa missing from the Arch package!" >&2; exit 1; }
grep -q 'usr/bin/tbxm$' "$PKG_LIST" || { echo "tbxm missing from the Arch package!" >&2; exit 1; }
grep -q 'usr/bin/toolsboxapp$' "$PKG_LIST" || { echo "app binary missing from the Arch package!" >&2; exit 1; }
grep -q '\.desktop$' "$PKG_LIST" || { echo "desktop file missing from the Arch package!" >&2; exit 1; }
echo "Arch package verified: app binary, tbxa, tbxm and desktop file present."
