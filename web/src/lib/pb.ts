import PocketBase from 'pocketbase';

/**
 * PocketBase serves the built site, so the API is on the same origin. For
 * `pnpm dev`, set `VITE_PB_URL=http://127.0.0.1:8090`.
 */
export const pbUrl: string =
	(import.meta.env.VITE_PB_URL as string | undefined) ??
	(typeof window === 'undefined' ? '' : window.location.origin);

export const pb = new PocketBase(pbUrl);

/** How far back the map loads observations; older cameras show "No recent image". */
export const OBSERVATION_WINDOW_MS = 3 * 60 * 60 * 1000;

/** A PocketBase filter date, e.g. `2026-12-12 08:10:00.000Z`. */
export function pbDate(d: Date): string {
	return d.toISOString().replace('T', ' ');
}
