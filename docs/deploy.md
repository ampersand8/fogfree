# Deploying fogfree

PLAN-0001 step 6. fogfree runs on one Linux server with systemd
(ADR-0003, ADR-0004):

| Unit | What it runs |
|------|--------------|
| `fogfree-pocketbase.service` | PocketBase on `127.0.0.1:8090`: database, auth, image files and the web app |
| `fogfree-workers.service` | `fogfree run`, the scheduled jobs |
| `fogfree-backup.timer` | `backup.sh` daily at 03:30 |

| Path | Contents |
|------|----------|
| `/opt/fogfree` | binaries, migrations, web build (replaced on each upgrade; the previous release is kept in `/opt/fogfree.old`) |
| `/var/lib/fogfree/pb_data` | PocketBase data: SQLite databases and stored images |
| `/etc/fogfree/fogfree.env` | secrets and settings (`root:fogfree`, mode 0640) |

## Prerequisites

- On the build machine (same CPU architecture as the server): rustup, pnpm,
  curl, unzip.
- On the server: systemd, `sqlite3` and `rsync` (for backups), and a reverse
  proxy for TLS (example below).

## Storage

The webcam job keeps every image (REQ-0001 Q6): about 36 cameras × 144 images
a day × ~160 KB ≈ **0.8 GB per day, ~300 GB per year**. Check the disk with
`du -sh /var/lib/fogfree/pb_data/storage` after the first days.

## First install

```sh
./deploy/build.sh                      # prints dist/fogfree-<version>-linux-<arch>.tar.gz
scp dist/fogfree-*.tar.gz server:/tmp/
ssh server
tar -C /tmp -xzf /tmp/fogfree-*.tar.gz
sudo /tmp/fogfree/install.sh           # first run only creates /etc/fogfree/fogfree.env
sudoedit /etc/fogfree/fogfree.env      # set a long random FOGFREE_PB_PASSWORD and FOGFREE_BACKUP_DIR
sudo /tmp/fogfree/install.sh           # installs, creates the workers' superuser, starts everything
```

Then create your own accounts (the workers' superuser is only for the workers):

```sh
sudo -u fogfree /opt/fogfree/bin/pocketbase superuser create you@example.ch '<password>' \
  --dir /var/lib/fogfree/pb_data
```

Log in to the admin UI at `https://<your host>/_/` with that superuser and
create your app user in the `users` collection (sign-up is disabled).

## Reverse proxy

PocketBase listens on localhost only. Example with Caddy (automatic HTTPS):

```text
fog.example.ch {
    reverse_proxy 127.0.0.1:8090
}
```

Realtime updates use server-sent events; Caddy passes them through without
extra settings. With nginx, set `proxy_buffering off;` for the location.

## Upgrade and rollback

Build and copy a new bundle, then run its `install.sh` again. Data and the env
file are kept; PocketBase applies new migrations on start.

To roll back the binaries: `sudo mv /opt/fogfree /opt/fogfree.bad && sudo mv
/opt/fogfree.old /opt/fogfree && sudo systemctl restart fogfree-pocketbase
fogfree-workers`. Migrations are not rolled back automatically; restore the
database from a backup if a migration has to be undone.

## Backups and restore

`backup.sh` writes to `FOGFREE_BACKUP_DIR` (for example a mounted NAS; it must
be writable by the `fogfree` user):

- `db/<date>/data.db` and `auxiliary.db`: consistent SQLite copies taken while
  PocketBase runs; the last 14 days are kept.
- `storage/`: all images, copied incrementally (nothing is deleted from the
  backup).

Run one by hand with `sudo systemctl start fogfree-backup.service` and check
`journalctl -u fogfree-backup`.

To restore: stop both services, copy `data.db` and `auxiliary.db` from a
`db/<date>` folder and `storage/` into `/var/lib/fogfree/pb_data/`, run
`chown -R fogfree:fogfree /var/lib/fogfree`, and start the services again.

## Smoke test after a deploy

- [ ] `systemctl status fogfree-pocketbase fogfree-workers` shows both active.
- [ ] `curl -fs http://127.0.0.1:8090/api/health` on the server answers "API is healthy".
- [ ] The site loads over HTTPS and shows the login form; logging in shows the map.
- [ ] Within 10 minutes `journalctl -u fogfree-workers` shows `job finished job="ingest-webcams"` with new images.
- [ ] Camera markers appear; a popup shows an image from the last 10 minutes.
- [ ] The admin UI lists `job_runs` rows with status `ok` for `heartbeat` and `ingest-webcams`.
- [ ] `sudo systemctl start fogfree-backup.service` succeeds and files appear in `FOGFREE_BACKUP_DIR`.
