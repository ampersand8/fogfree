#!/usr/bin/env bash
# Back up PocketBase data to $FOGFREE_BACKUP_DIR (e.g. a mounted NAS):
# - a consistent copy of the SQLite databases (sqlite3 .backup, safe while running)
# - the stored images, copied incrementally (rsync without --delete, so images
#   deleted on the server stay in the backup)
set -euo pipefail

data=/var/lib/fogfree/pb_data
dest="${FOGFREE_BACKUP_DIR:?FOGFREE_BACKUP_DIR is not set}"
day="$(date +%F)"

mkdir -p "$dest/db/$day" "$dest/storage"
for db in data.db auxiliary.db; do
  [[ -f "$data/$db" ]] && sqlite3 "$data/$db" ".backup '$dest/db/$day/$db'"
done
[[ -d "$data/storage" ]] && rsync -a "$data/storage/" "$dest/storage/"

# Keep 14 daily database copies.
find "$dest/db" -mindepth 1 -maxdepth 1 -type d | sort | head -n -14 | xargs -r rm -rf
echo "backup $day done: $(du -sh "$dest" | cut -f1) in $dest"
