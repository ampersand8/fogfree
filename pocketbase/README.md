# PocketBase

PocketBase is the data store, auth and static file server (ADR-0003). Its
version is pinned in [`VERSION`](VERSION); read the release notes before
bumping it (PocketBase is pre-1.0).

- `pb_migrations/`: schema migrations, checked in (added in plan step 2).
- `pb_data/`: local data, never committed.
- `bin/`: downloaded binaries, never committed.

Run locally (serves `../web/build`, so run `pnpm build` in `web/` first):

```sh
./pocketbase/dev.sh
```

Then open <http://127.0.0.1:8090/_/> to create the first superuser.
