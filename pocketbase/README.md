# PocketBase

PocketBase is the data store, auth and static file server (ADR-0003). Its
version is pinned in [`VERSION`](VERSION); read the release notes before
bumping it (PocketBase is pre-1.0).

- `pb_migrations/`: schema migrations (JS), checked in and applied
  automatically on `serve`. Never edit an applied migration; add a new one.
- `tests/rules.sh`: integration test for the schema and access rules; run it
  against a fresh `./pocketbase/dev.sh` (CI does).
- `pb_data/`: local data, never committed.
- `bin/`: downloaded binaries, never committed.

Run locally (serves `../web/build`, so run `pnpm build` in `web/` first):

```sh
./pocketbase/dev.sh
```

Then open <http://127.0.0.1:8090/_/> to create the first superuser.

## Access model

- **Superusers** (the Rust workers, and Simon in the admin UI) can write.
- **Users** (just Simon, created by a superuser; sign-up is disabled) can read
  every collection.
- **Anonymous** visitors see nothing.

## Collections

| Collection | Purpose | Design |
|------------|---------|--------|
| `cameras` | Webcam registry: source, location, altitude, pose | ADR-0005, ADR-0009 |
| `observations` | One image per camera and time, plus its classification | ADR-0006 |
| `regions` | GeoJSON regions for fog-top estimation | ADR-0008 |
| `fogtop_estimates` | Fog-top interval per region and time | ADR-0008 |
| `forecast_grids` | Open-Meteo point grid per run and valid hour (JSON file) | ADR-0007 |
| `layers` | Rendered PNG overlays with bounds | ADR-0008 |
| `job_runs` | Worker job history for staleness and debugging | ADR-0004 |
