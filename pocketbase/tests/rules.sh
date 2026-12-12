#!/usr/bin/env bash
# Integration test for the PocketBase schema and access rules (PLAN-0001 step 2).
# Expects a fresh PocketBase started by ./pocketbase/dev.sh on PB_URL, with its
# data dir at pocketbase/pb_data. Needs curl and jq.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
url="${PB_URL:-http://127.0.0.1:8090}"
bin="$("$here/dev.sh" --download | tail -1)"
fail=0

check() { # name expected actual
  if [[ "$2" == "$3" ]]; then echo "ok   $1"; else echo "FAIL $1: expected '$2', got '$3'"; fail=1; fi
}
status() { curl -s -o /dev/null -w '%{http_code}' "$@"; }

"$bin" superuser upsert ci@example.invalid ci-password-123 --dir "$here/pb_data" >/dev/null
su_token="$(curl -fs -X POST "$url/api/collections/_superusers/auth-with-password" \
  -H 'Content-Type: application/json' \
  -d '{"identity":"ci@example.invalid","password":"ci-password-123"}' | jq -r .token)"
su=(-H "Authorization: $su_token")

# All expected collections exist.
names="$(curl -fs "${su[@]}" "$url/api/collections?perPage=200" | jq -r '[.items[].name] | sort | join(",")')"
for c in cameras observations regions fogtop_estimates forecast_grids layers job_runs; do
  check "collection $c exists" yes "$([[ ",$names," == *",$c,"* ]] && echo yes || echo no)"
done

# Self-registration is disabled.
check "anonymous cannot sign up" 403 "$(status -X POST "$url/api/collections/users/records" \
  -H 'Content-Type: application/json' \
  -d '{"email":"x@example.invalid","password":"password-123","passwordConfirm":"password-123"}')"

# A superuser (the workers) can write; create Simon's user and a camera.
curl -fs "${su[@]}" -X POST "$url/api/collections/users/records" -H 'Content-Type: application/json' \
  -d '{"email":"simon@example.invalid","password":"user-password-123","passwordConfirm":"user-password-123"}' >/dev/null
cam_status="$(status "${su[@]}" -X POST "$url/api/collections/cameras/records" -H 'Content-Type: application/json' \
  -d '{"source":"test","external_id":"cam-1","name":"Test cam","lat":47.0,"lon":8.0,"enabled":true}')"
check "superuser can create camera" 200 "$cam_status"
check "duplicate (source, external_id) rejected" 400 "$(status "${su[@]}" -X POST "$url/api/collections/cameras/records" \
  -H 'Content-Type: application/json' -d '{"source":"test","external_id":"cam-1","lat":47.0,"lon":8.0}')"

user_token="$(curl -fs -X POST "$url/api/collections/users/auth-with-password" -H 'Content-Type: application/json' \
  -d '{"identity":"simon@example.invalid","password":"user-password-123"}' | jq -r .token)"

# Anonymous visitors see nothing; the user can read but not write.
check "anonymous sees no cameras" 0 "$(curl -fs "$url/api/collections/cameras/records" | jq .totalItems)"
check "user sees cameras" 1 "$(curl -fs -H "Authorization: $user_token" "$url/api/collections/cameras/records" | jq .totalItems)"
check "user cannot create camera" 403 "$(status -H "Authorization: $user_token" -X POST "$url/api/collections/cameras/records" \
  -H 'Content-Type: application/json' -d '{"source":"test","external_id":"cam-2","lat":47.0,"lon":8.0}')"
for c in observations regions fogtop_estimates forecast_grids layers job_runs; do
  check "user can list $c" 200 "$(status -H "Authorization: $user_token" "$url/api/collections/$c/records")"
  check "anonymous sees no $c" 0 "$(curl -fs "$url/api/collections/$c/records" | jq .totalItems)"
done

# Class values match fogfree_core::FogClass (REQ-0001/AC-02).
classes="$(curl -fs "${su[@]}" "$url/api/collections/observations" | jq -r '.fields[] | select(.name=="class") | .values | join(",")')"
check "observation classes match FogClass" "clear,in_fog,above_fog,unusable" "$classes"

exit $fail
