# ADR-0006: Classify webcam images with Claude Haiku via the Message Batches API

- **Status:** Proposed
- **Date:** 2026-12-12
- **Related:** REQ-0001 (Q4, AC-02, AC-06, AC-09)

## Context

Each webcam image must be classified as `clear`, `in_fog`, `above_fog` or
`unusable` (AC-02). Simon chose a small multimodal model (Claude Haiku) via the
Batch API and accepts the latency (Q4).

## Options considered

1. **Image heuristics** (contrast, edges vs reference image). Cheap, needs per
   camera tuning, weak at telling "in fog" from "above fog".
2. **Claude Haiku 5.5 (`claude-haiku-5-5`), Message Batches API.** No training
   data needed, handles the "sea of fog" case, 50 % batch discount.
3. **Self-trained classifier.** Best long-term, needs a labelled dataset first.

## Decision

**Option 2**, with the history kept (Q6) so option 3 stays possible later.

- Requests go to `POST /v1/messages/batches` over plain HTTPS from Rust (there
  is no official Rust SDK). Each request: one image (base64, downscaled to
  ~1000 px wide to save tokens), a fixed system prompt with definitions and
  examples, and **structured output** (`output_config.format`, JSON schema):

  ```json
  { "class": "clear|in_fog|above_fog|unusable",
    "confidence": 0.0,
    "unusable_reason": "night|precipitation|lens|outage|null",
    "fog_sea_sectors": [false, true, true, false, ...] }
  ```

  `fog_sea_sectors` reports, for N vertical strips of the image, whether a fog
  surface is visible below the horizon; it feeds ADR-0009 for calibrated cams.
- The `classify` job submits new observations as one batch per run and a later
  run collects finished results, keyed by `custom_id` (= observation id).
- An evaluation set of hand-labelled images (start with ~200) measures accuracy
  before and after prompt changes.

## Consequences

- **Latency vs AC-06:** batches usually finish within minutes but are only
  guaranteed within 24 h. The "now" layer is refreshed as results arrive, and
  AC-05's staleness marker makes delays visible. If batches turn out slow in
  practice, switch individual daylight runs to the regular Messages API (2x
  price) without changing anything else.
- **Cost (estimate, to verify):** ~300 cams × 4/h × 10 daylight h ≈ 12k
  images/day; at ~1k input tokens per downscaled image, ~100 output tokens and
  Haiku 5.5 batch pricing (half of USD 0.10 / 0.50 per M tokens) that is roughly
  USD 1/day (~USD 30/month). Prompt caching of the system prompt, skipping night
  images and skipping unchanged frames reduce it further.
- Needs an `ANTHROPIC_API_KEY` on the server (environment, never committed).
- Image data is sent to Anthropic; fine for public webcam images.
