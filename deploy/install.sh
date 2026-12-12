#!/usr/bin/env bash
# Install or upgrade fogfree from an unpacked bundle (see build.sh). Run as root
# from inside the bundle directory. Idempotent: an upgrade keeps data and the
# env file, replaces binaries and the web build, and restarts the services.
#
#   /opt/fogfree            binaries, migrations, web build (replaced on upgrade)
#   /var/lib/fogfree        PocketBase data (database + images)
#   /etc/fogfree/fogfree.env secrets, mode 0600
set -euo pipefail

[[ $EUID -eq 0 ]] || { echo "run as root" >&2; exit 1; }
src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

id fogfree >/dev/null 2>&1 ||
  useradd --system --home-dir /var/lib/fogfree --shell /usr/sbin/nologin fogfree
install -d -o fogfree -g fogfree -m 0750 /var/lib/fogfree
install -d -m 0755 /etc/fogfree
if [[ ! -f /etc/fogfree/fogfree.env ]]; then
  install -o root -g fogfree -m 0640 "$src/fogfree.env.example" /etc/fogfree/fogfree.env
  echo "Created /etc/fogfree/fogfree.env: fill in the credentials, then run this script again."
  exit 0
fi

# Swap in the new release; the previous one stays in /opt/fogfree.old for rollback.
rm -rf /opt/fogfree.new /opt/fogfree.old
cp -r "$src" /opt/fogfree.new
if [[ -e /opt/fogfree ]]; then mv /opt/fogfree /opt/fogfree.old; fi
mv /opt/fogfree.new /opt/fogfree

install -m 0644 "$src"/systemd/*.service "$src"/systemd/*.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now fogfree-pocketbase.service

# The workers log in as a PocketBase superuser; create or update it from the env file.
set -a; source /etc/fogfree/fogfree.env; set +a
sudo -u fogfree /opt/fogfree/bin/pocketbase superuser upsert \
  "$FOGFREE_PB_EMAIL" "$FOGFREE_PB_PASSWORD" --dir /var/lib/fogfree/pb_data >/dev/null

systemctl enable fogfree-workers.service fogfree-backup.timer
systemctl restart fogfree-pocketbase.service fogfree-workers.service
systemctl start fogfree-backup.timer
echo "Installed $(cat /opt/fogfree/VERSION)."
