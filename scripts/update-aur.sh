#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
AUR_DIR="$REPO_ROOT/aur/toolsboxapp-bin"
PKGBUILD="$AUR_DIR/PKGBUILD"
SRCINFO="$AUR_DIR/.SRCINFO"

VERSION=""
TAG=""
PKG_PATH=""
DO_PUSH=false

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --tag) TAG="$2"; shift 2 ;;
    --pkg-path) PKG_PATH="$2"; shift 2 ;;
    --push) DO_PUSH=true; shift ;;
    -h|--help)
      echo "Usage: $(basename "$0") [--version VERSION] [--tag TAG] [--pkg-path FILE] [--push]"
      exit 0
      ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [ -z "$VERSION" ] || [ -z "$TAG" ]; then
  LATEST_JSON="$(curl -fsSL https://api.github.com/repos/RackRunner1/ToolsBoXApp/releases/latest)"
  TAG="$(echo "$LATEST_JSON" | grep -m1 '"tag_name":' | cut -d '"' -f 4)"
  PKG_NAME="$(echo "$LATEST_JSON" | grep -o 'toolsboxapp-[0-9.]\+-[0-9]\+-x86_64\.pkg\.tar\.zst' | head -n1)"
  VERSION="$(echo "$PKG_NAME" | sed -E 's/toolsboxapp-([0-9.]+)-[0-9]+-x86_64\.pkg\.tar\.zst/\1/')"
fi

if ! printf '%s' "$VERSION" | grep -Eq '^[A-Za-z0-9][A-Za-z0-9._+-]*$' \
  || printf '%s' "$VERSION" | grep -q '\.\.'
then
  echo "Invalid package version: $VERSION" >&2
  exit 1
fi
if ! printf '%s' "$TAG" | grep -Eq '^[A-Za-z0-9][A-Za-z0-9._+-]*$' \
  || printf '%s' "$TAG" | grep -q '\.\.'
then
  echo "Invalid release tag: $TAG" >&2
  exit 1
fi

echo "Updating AUR package toolsboxapp-bin to version $VERSION (tag $TAG)..."

if [ -n "$PKG_PATH" ] && [ -f "$PKG_PATH" ]; then
  TAR_SHA256="$(sha256sum "$PKG_PATH" | cut -d' ' -f1)"
else
  CHECKSUMS_URL="https://github.com/RackRunner1/ToolsBoXApp/releases/download/${TAG}/checksums.txt"
  CHECKSUMS="$(curl -fsSL --proto '=https' --proto-redir '=https' "$CHECKSUMS_URL")"
  EXPECTED_TAR="toolsboxapp-${VERSION}-1-x86_64.pkg.tar.zst"
  TAR_SHA256="$(printf '%s\n' "$CHECKSUMS" | awk -v name="$EXPECTED_TAR" '$2 == name { print $1; exit }')"
fi

LICENSE_SHA256="$(sha256sum "$REPO_ROOT/LICENSE" | cut -d' ' -f1)"

printf '%s' "$TAR_SHA256" | grep -Eq '^[0-9a-f]{64}$' \
  || { echo "Could not determine a valid SHA256 for pkg.tar.zst" >&2; exit 1; }
printf '%s' "$LICENSE_SHA256" | grep -Eq '^[0-9a-f]{64}$' \
  || { echo "Could not determine a valid SHA256 for LICENSE" >&2; exit 1; }

LICENSE_URL="https://raw.githubusercontent.com/RackRunner1/ToolsBoXApp/${TAG}/LICENSE"

cat > "$PKGBUILD" <<EOF
# Maintainer: RackRunner1 <https://github.com/RackRunner1>
pkgname=toolsboxapp-bin
pkgver=${VERSION}
pkgrel=1
pkgdesc="Desktop toolbox (ToolsBoXMachine content)"
arch=('x86_64')
url="https://github.com/RackRunner1/ToolsBoXApp"
license=('Unlicense')
depends=('glibc' 'gcc-libs' 'gtk3' 'libsoup3' 'webkit2gtk-4.1' 'curl' 'hicolor-icon-theme')
provides=('toolsboxapp')
conflicts=('toolsboxapp')
options=('!debug')

_tag="${TAG}"
source_x86_64=("https://github.com/RackRunner1/ToolsBoXApp/releases/download/\${_tag}/toolsboxapp-\${pkgver}-\${pkgrel}-\${CARCH}.pkg.tar.zst"
               "LICENSE::${LICENSE_URL}")
sha256sums_x86_64=('${TAR_SHA256}'
                  '${LICENSE_SHA256}')

package() {
    cp -dr --no-preserve=ownership "\${srcdir}/usr" "\${pkgdir}/"
    install -Dm644 "\${srcdir}/LICENSE" "\${pkgdir}/usr/share/licenses/\${pkgname}/LICENSE"
}
EOF

cat > "$SRCINFO" <<EOF
pkgbase = toolsboxapp-bin
	pkgdesc = Desktop toolbox (ToolsBoXMachine content)
	pkgver = ${VERSION}
	pkgrel = 1
	url = https://github.com/RackRunner1/ToolsBoXApp
	arch = x86_64
	license = Unlicense
	depends = glibc
	depends = gcc-libs
	depends = gtk3
	depends = libsoup3
	depends = webkit2gtk-4.1
	depends = curl
	depends = hicolor-icon-theme
	provides = toolsboxapp
	conflicts = toolsboxapp
	options = !debug
	source_x86_64 = https://github.com/RackRunner1/ToolsBoXApp/releases/download/${TAG}/toolsboxapp-${VERSION}-1-x86_64.pkg.tar.zst
	source_x86_64 = LICENSE::${LICENSE_URL}
	sha256sums_x86_64 = ${TAR_SHA256}
	sha256sums_x86_64 = ${LICENSE_SHA256}

pkgname = toolsboxapp-bin
EOF

echo "PKGBUILD and .SRCINFO updated successfully."

if [ "$DO_PUSH" = "true" ]; then
  AUR_REPO_URL="ssh://aur@aur.archlinux.org/toolsboxapp-bin.git"
  TMP_AUR="$(mktemp -d)"
  trap 'rm -rf "$TMP_AUR"' EXIT
  git clone "$AUR_REPO_URL" "$TMP_AUR"
  cp "$PKGBUILD" "$SRCINFO" "$TMP_AUR/"
  (
    cd "$TMP_AUR"
    git config user.name "RackRunner1"
    git config user.email "rackrunner1@users.noreply.github.com"
    git add PKGBUILD .SRCINFO
    if git diff --cached --quiet; then
      echo "AUR is already up-to-date."
    else
      git commit -m "Update to $VERSION"
      git push origin master
      echo "Pushed update to AUR."
    fi
  )
fi
