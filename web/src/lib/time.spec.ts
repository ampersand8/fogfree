import { describe, expect, it } from 'vitest';
import { isStale } from './time';

// covers: REQ-0001/AC-05 (staleness threshold helper)
describe('isStale', () => {
	const now = new Date('2026-12-12T12:00:00Z');

	it('is fresh within the threshold', () => {
		expect(isStale(new Date('2026-12-12T11:45:00Z'), now)).toBe(false);
	});

	it('is stale beyond the threshold', () => {
		expect(isStale(new Date('2026-12-12T11:29:00Z'), now)).toBe(true);
	});
});
