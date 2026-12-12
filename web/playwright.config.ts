import { defineConfig } from '@playwright/test';

// End-to-end tests run against a real PocketBase serving `build/` (see
// `pocketbase/dev.sh`); CI starts it before `pnpm test:e2e`.
export default defineConfig({
	testDir: 'e2e',
	use: {
		baseURL: process.env.E2E_BASE_URL ?? 'http://127.0.0.1:8090',
		trace: 'off'
	}
});
