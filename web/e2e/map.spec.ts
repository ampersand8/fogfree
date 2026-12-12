import { expect, test, type APIRequestContext } from '@playwright/test';

// Seeds its own user, camera and observation with superuser credentials from
// the environment (the same ones CI uses for the worker tests).
const SU_EMAIL = process.env.FOGFREE_PB_EMAIL ?? 'ci@example.invalid';
const SU_PASSWORD = process.env.FOGFREE_PB_PASSWORD ?? 'ci-password-123';
const USER = { email: 'e2e@example.invalid', password: 'e2e-password-123' };

// A 1x1 PNG.
const PNG = Buffer.from(
	'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
	'base64'
);

async function seed(request: APIRequestContext) {
	const auth = await request.post('/api/collections/_superusers/auth-with-password', {
		data: { identity: SU_EMAIL, password: SU_PASSWORD }
	});
	expect(auth.ok()).toBe(true);
	const headers = { Authorization: ((await auth.json()) as { token: string }).token };

	// Ignore "already exists" so the test can run twice against one PocketBase.
	await request.post('/api/collections/users/records', {
		headers,
		data: { ...USER, passwordConfirm: USER.password, verified: true }
	});
	const externalId = `e2e-${crypto.randomUUID().slice(0, 8)}`;
	const camera = await request.post('/api/collections/cameras/records', {
		headers,
		data: {
			source: 'e2e',
			external_id: externalId,
			name: `E2E Cam ${externalId}`,
			lat: 46.95,
			lon: 7.44,
			altitude_m: 540,
			attribution: 'Source: test',
			enabled: true
		}
	});
	expect(camera.ok()).toBe(true);
	const { id, name } = (await camera.json()) as { id: string; name: string };
	const obs = await request.post('/api/collections/observations/records', {
		headers,
		multipart: {
			camera: id,
			captured_at: new Date().toISOString().replace('T', ' '),
			image: { name: 'e2e.png', mimeType: 'image/png', buffer: PNG }
		}
	});
	expect(obs.ok()).toBe(true);
	return name;
}

// covers: REQ-0001/AC-03 (select a marker: latest image, time, class)
test('shows a camera popup with the latest image after login', async ({ page, request }) => {
	const cameraName = await seed(request);
	// Keep the test offline: an empty style instead of the swisstopo base map.
	await page.route('https://vectortiles.geo.admin.ch/**', (route) =>
		route.fulfill({ json: { version: 8, sources: {}, layers: [] } })
	);

	await page.goto('/');
	await page.getByLabel('Email').fill(USER.email);
	await page.getByLabel('Password').fill(USER.password);
	await page.getByRole('button', { name: 'Log in' }).click();

	await page.getByRole('button', { name: `Camera ${cameraName}` }).click();
	const popup = page.locator('.camera-popup');
	await expect(popup).toContainText(`${cameraName} (540 m)`);
	await expect(popup).toContainText(/as of \d{2}:\d{2}/);
	await expect(popup).not.toContainText('stale');
	await expect(popup).toContainText('Not classified yet');
	await expect(popup.getByRole('img')).toHaveAttribute('src', /\/api\/files\/.+\?thumb=400x0$/);

	// Realtime: a camera added by the workers appears without a reload.
	const laterCamera = await seed(request);
	await expect(page.getByRole('button', { name: `Camera ${laterCamera}` })).toBeVisible();
});
