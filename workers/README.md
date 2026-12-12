# fogfree workers

Rust workers that fetch, classify and estimate, and write results to
PocketBase (ADR-0002, ADR-0004). One binary, `fogfree`:

```sh
fogfree jobs            # list jobs and their cron schedules
fogfree job heartbeat   # run one job once (debugging)
fogfree run             # run the in-process scheduler until SIGTERM / Ctrl-C
```

## Jobs

| Job | Schedule | What it does |
|-----|----------|--------------|
| `heartbeat` | every 5 min | records that the worker is alive |
| `ingest-webcams` | every 10 min (at :02, :12, ...) | syncs MeteoSwiss cameras into `cameras` and stores each new image in `observations`; captures already stored are not downloaded again |

## Configuration (environment variables)

| Variable | Required | Meaning |
|----------|----------|---------|
| `FOGFREE_PB_URL` | no (default `http://127.0.0.1:8090`) | PocketBase base URL |
| `FOGFREE_PB_EMAIL` | yes | superuser the workers log in as |
| `FOGFREE_PB_PASSWORD` | yes | its password |
| `RUST_LOG` | no (default `info`) | log filter, e.g. `fogfree=debug` |

## Crates

| Crate | Purpose |
|-------|---------|
| `crates/core` | domain types (`FogClass`, ...) |
| `crates/pocketbase` | typed PocketBase REST client |
| `crates/sources` | webcam sources (`WebcamSource`, MeteoSwiss/Roundshot) |
| `crates/cli` | the `fogfree` binary: config, job registry, runner, scheduler |

## Tests

`cargo test` runs unit tests and tests against a mocked PocketBase. Tests
against a real PocketBase run when `FOGFREE_TEST_PB_URL`,
`FOGFREE_TEST_PB_EMAIL` and `FOGFREE_TEST_PB_PASSWORD` are set (CI does this
after `pocketbase/tests/rules.sh` creates the superuser).
