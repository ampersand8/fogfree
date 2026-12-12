#!/usr/bin/env bash
# Download the pinned PocketBase (see VERSION) and run it locally, serving the
# static web build from ../web/build and applying migrations from pb_migrations.
#
#   ./pocketbase/dev.sh            # serve on http://127.0.0.1:8090
#   ./pocketbase/dev.sh --download # only download the binary (used by CI)
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
version="$(tr -d '[:space:]' < "$here/VERSION")"
bin_dir="$here/bin"
bin="$bin_dir/pocketbase-$version"

if [[ ! -x "$bin" ]]; then
  case "$(uname -s)" in
    Linux) os=linux ;;
    Darwin) os=darwin ;;
    *) echo "unsupported OS: $(uname -s)" >&2; exit 1 ;;
  esac
  case "$(uname -m)" in
    x86_64 | amd64) arch=amd64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
  url="https://github.com/pocketbase/pocketbase/releases/download/v${version}/pocketbase_${version}_${os}_${arch}.zip"
  echo "Downloading PocketBase $version ($os/$arch)..."
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  curl -fsSL -o "$tmp/pb.zip" "$url"
  unzip -q "$tmp/pb.zip" pocketbase -d "$tmp"
  mkdir -p "$bin_dir"
  mv "$tmp/pocketbase" "$bin"
  chmod +x "$bin"
fi

if [[ "${1:-}" == "--download" ]]; then
  echo "$bin"
  exit 0
fi

exec "$bin" serve \
  --dir "$here/pb_data" \
  --migrationsDir "$here/pb_migrations" \
  --publicDir "$here/../web/build" \
  --http 127.0.0.1:8090 \
  "$@"
