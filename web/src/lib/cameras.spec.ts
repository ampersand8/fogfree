import { describe, expect, it } from 'vitest';
import {
	type Camera,
	type Observation,
	cameraViews,
	classLabel,
	formatTime,
	imageUrl,
	markerState,
	parsePbDate,
	popupText
} from './cameras';

const cam = (id: string, name: string, enabled = true): Camera => ({
	id,
	name,
	lat: 46.9,
	lon: 7.4,
	altitude_m: 1031.5,
	attribution: 'Source: MeteoSwiss',
	page_url: '',
	enabled
});

const obs = (
	id: string,
	camera: string,
	at: string,
	cls: Observation['class'] = ''
): Observation => ({
	id,
	collectionId: 'pbc_obs',
	camera,
	captured_at: at,
	image: 'a_1.jpg',
	class: cls,
	confidence: null
});

const now = parsePbDate('2026-12-12 08:15:00.000Z');

describe('cameraViews', () => {
	// covers: REQ-0001/AC-03 (marker shows the latest image)
	it('joins each enabled camera with its newest observation', () => {
		const views = cameraViews(
			[cam('b', 'Zermatt'), cam('a', 'Chaumont'), cam('c', 'Off', false)],
			[
				obs('o1', 'a', '2026-12-12 08:00:00.000Z'),
				obs('o2', 'a', '2026-12-12 08:10:00.000Z'),
				obs('o3', 'c', '2026-12-12 08:10:00.000Z')
			]
		);
		expect(views.map((v) => [v.camera.id, v.latest?.id ?? null])).toEqual([
			['a', 'o2'],
			['b', null]
		]);
	});
});

describe('popupText', () => {
	// covers: REQ-0001/AC-03, REQ-0001/AC-05 (time and class, stale marking)
	it('shows local time, class and staleness', () => {
		const fresh = popupText(
			{
				camera: cam('a', 'Chaumont'),
				latest: obs('o', 'a', '2026-12-12 08:10:00.000Z', 'above_fog')
			},
			now
		);
		expect(fresh).toEqual({
			title: 'Chaumont (1032 m)',
			time: 'as of 09:10',
			stale: false,
			label: 'Above the fog'
		});

		const old = popupText(
			{ camera: cam('a', 'Chaumont'), latest: obs('o', 'a', '2026-12-12 07:40:00.000Z') },
			now
		);
		expect(old.stale).toBe(true);
		expect(old.label).toBe('Not classified yet');
	});

	it('handles a camera without images', () => {
		expect(popupText({ camera: cam('a', 'Chaumont'), latest: null }, now).time).toBe(
			'No recent image'
		);
	});
});

describe('markerState', () => {
	it('prefers stale over the class', () => {
		const c = cam('a', 'A');
		expect(markerState({ camera: c, latest: null }, now)).toBe('stale');
		expect(
			markerState({ camera: c, latest: obs('o', 'a', '2026-12-12 08:10:00.000Z') }, now)
		).toBe('unclassified');
		expect(
			markerState(
				{ camera: c, latest: obs('o', 'a', '2026-12-12 08:10:00.000Z', 'in_fog') },
				now
			)
		).toBe('in_fog');
		expect(
			markerState(
				{ camera: c, latest: obs('o', 'a', '2026-12-12 07:00:00.000Z', 'in_fog') },
				now
			)
		).toBe('stale');
	});
});

describe('helpers', () => {
	it('builds file and thumbnail URLs', () => {
		const o = obs('o1', 'a', '2026-12-12 08:10:00.000Z');
		expect(imageUrl('http://pb', o)).toBe('http://pb/api/files/pbc_obs/o1/a_1.jpg');
		expect(imageUrl('http://pb', o, '400x0')).toBe(
			'http://pb/api/files/pbc_obs/o1/a_1.jpg?thumb=400x0'
		);
	});

	it('formats summer time too', () => {
		expect(formatTime(parsePbDate('2026-07-01 06:05:00.000Z'))).toBe('08:05');
		expect(classLabel('clear')).toBe('Clear');
	});
});
