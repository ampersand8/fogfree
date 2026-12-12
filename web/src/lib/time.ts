/** Default staleness threshold for webcam data (REQ-0001/AC-05). */
export const WEBCAM_STALE_AFTER_MS = 30 * 60 * 1000;

/** True when a timestamp is older than the threshold, relative to `now`. */
export function isStale(
	observedAt: Date,
	now: Date,
	staleAfterMs = WEBCAM_STALE_AFTER_MS
): boolean {
	return now.getTime() - observedAt.getTime() > staleAfterMs;
}
