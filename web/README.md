# fogfree web

SvelteKit frontend (ADR-0002, ADR-0010), built as a static site and served by
PocketBase from `pb_public` (ADR-0003).

```sh
pnpm install
VITE_PB_URL=http://127.0.0.1:8090 pnpm dev   # dev server against a local PocketBase
pnpm lint     # prettier + eslint
pnpm check    # svelte-check / TypeScript
pnpm test     # vitest
pnpm build    # static build into ./build
pnpm test:e2e # Playwright against PocketBase serving ./build (E2E_BASE_URL, default :8090)
```

The e2e test seeds its own user and camera with the superuser in
`FOGFREE_PB_EMAIL` / `FOGFREE_PB_PASSWORD`.

The base map is the swisstopo light base map (vector tiles, free under fair
use with attribution "© swisstopo"; no key needed).
