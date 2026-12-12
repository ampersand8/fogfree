// Camera markers and their popups (REQ-0001/AC-03, AC-05). Pure functions, so
// the data mapping is tested without a browser or PocketBase.

import { isStale } from './time.js';

export type FogClass = 'clear' | 'in_fog' | 'above_fog' | 'unusable';

/** A `cameras` record, as far as the map needs it. */
export interface Camera {
	id: string;
	name: string;
	lat: number;
	lon: number;
	altitude_m: number | null;
	attribution: string;
	page_url: string;
	enabled: boolean;
}

/** An `observations` record. `class` is empty until the classifier ran. */
export interface Observation {
	id: string;
	collectionId: string;
	camera: string;
	captured_at: string;
	image: string;
	class: FogClass | '';
	confidence: number | null;
}

/** Everything a marker and its popup show. */
export interface CameraView {
	camera: Camera;
	latest: Observation | null;
}

const CLASS_LABELS: Record<FogClass, string> = {
	clear: 'Clear',
	in_fog: 'In fog',
	above_fog: 'Above the fog',
	unusable: 'Unusable'
};

/** Human label for a classification; observations aren't classified before plan step 7. */
export function classLabel(c: FogClass | '' | undefined): string {
	return c ? CLASS_LABELS[c] : 'Not classified yet';
}

/** PocketBase stores dates as `2026-12-12 08:10:00.000Z`. */
export function parsePbDate(s: string): Date {
	return new Date(s.replace(' ', 'T'));
}

/** "08:10" in Swiss local time. */
export function formatTime(d: Date): string {
	return d.toLocaleTimeString('de-CH', {
		hour: '2-digit',
		minute: '2-digit',
		timeZone: 'Europe/Zurich'
	});
}

/** The newest observation per camera id. */
export function latestByCamera(observations: Observation[]): Map<string, Observation> {
	const latest = new Map<string, Observation>();
	for (const o of observations) {
		const current = latest.get(o.camera);
		if (!current || parsePbDate(o.captured_at) > parsePbDate(current.captured_at)) {
			latest.set(o.camera, o);
		}
	}
	return latest;
}

/** Enabled cameras joined with their latest observation, sorted by name. */
export function cameraViews(cameras: Camera[], observations: Observation[]): CameraView[] {
	const latest = latestByCamera(observations);
	return cameras
		.filter((c) => c.enabled)
		.map((camera) => ({ camera, latest: latest.get(camera.id) ?? null }))
		.sort((a, b) => a.camera.name.localeCompare(b.camera.name));
}

/** URL of a stored image, optionally as a PocketBase thumbnail (e.g. `400x0`). */
export function imageUrl(baseUrl: string, o: Observation, thumb?: string): string {
	const url = `${baseUrl}/api/files/${o.collectionId}/${o.id}/${encodeURIComponent(o.image)}`;
	return thumb ? `${url}?thumb=${thumb}` : url;
}

export type MarkerState = FogClass | 'unclassified' | 'stale';

/** What the marker colour shows: stale wins, then the class. */
export function markerState(view: CameraView, now: Date): MarkerState {
	if (!view.latest || isStale(parsePbDate(view.latest.captured_at), now)) return 'stale';
	return view.latest.class || 'unclassified';
}

/** Text for the popup, without the image. */
export function popupText(view: CameraView, now: Date) {
	const { camera, latest } = view;
	const altitude = camera.altitude_m == null ? '' : ` (${Math.round(camera.altitude_m)} m)`;
	if (!latest) {
		return { title: camera.name + altitude, time: 'No recent image', stale: true, label: '' };
	}
	const at = parsePbDate(latest.captured_at);
	return {
		title: camera.name + altitude,
		time: `as of ${formatTime(at)}`,
		stale: isStale(at, now),
		label: classLabel(latest.class)
	};
}
