#!/usr/bin/env bash
# Build a deployable bundle: dist/fogfree-<version>-linux-<arch>.tar.gz with
# the worker binary, the PocketBase binary, migrations, the web build and the
# deploy files. Run on a Linux machine with the same CPU architecture as the
# server (needs rustup, pnpm, curl, unzip).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(git describe --always --dirty)"
arch="$(uname -m)"
out="$root/dist/fogfree"
rm -rf "$out"
mkdir -p "$out/bin"

(cd workers && cargo build --release --locked)
cp workers/target/release/fogfree "$out/bin/"

(cd web && pnpm install --frozen-lockfile && pnpm build)
cp -r web/build "$out/pb_public"

cp "$(./pocketbase/dev.sh --download | tail -n1)" "$out/bin/pocketbase"
cp -r pocketbase/pb_migrations "$out/"
cp -r deploy/systemd deploy/install.sh deploy/backup.sh deploy/fogfree.env.example "$out/"
echo "$version" > "$out/VERSION"

tarball="$root/dist/fogfree-$version-linux-$arch.tar.gz"
tar -C "$root/dist" -czf "$tarball" fogfree
echo "$tarball"
