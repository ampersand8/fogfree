# CLAUDE.md

Guidance for Claude (and other AI assistants) working in this repository.

## Project

fogfree shows a map of Switzerland with fog-free areas now (from webcams) and
over the next 24 h (from MeteoSwiss forecasts). See `README.md`.

## The process is the product

Follow `docs/sdlc.md`. In short:

1. **Never write application code without an approved requirement, accepted
   ADRs and an approved plan step.** If they don't exist, draft them and stop for
   review.
2. **Work in small steps.** One plan step per PR. If a step grows past ~400
   changed lines, split it and update the plan.
3. **Ask, don't assume.** When the spec is ambiguous, add an entry under
   "Open questions" in the requirement and ask. Do not invent product decisions.
4. **Keep docs and code in sync.** If implementation reveals that a decision was
   wrong, propose a superseding ADR instead of quietly diverging.
5. **Trace everything.** Tests and PR descriptions reference acceptance criteria
   ids such as `REQ-0001/AC-03`.

## Conventions

- Documents are Markdown. Requirement and plan files are numbered `NNNN-slug.md`;
  ADRs follow the same scheme in `docs/adr/`.
- Statuses: requirements `Draft | Approved | Superseded`; ADRs
  `Proposed | Accepted | Superseded by ADR-NNNN`; plans `Draft | Approved | Done`.
- Commit messages: imperative mood, reference the issue (e.g. `Add webcam
  ingestion job (#12)`).
- Do not commit secrets. API keys go in user secrets / environment variables and
  are documented in `README.md` by name only.

## Tech stack

Decided in [ADR-0002](docs/adr/0002-tech-stack.md): **Rust** backend
(ingestion/processing workers) and **SvelteKit** (TypeScript) frontend,
self-hosted with **PocketBase** as data store, auth and static file server
([ADR-0003](docs/adr/0003-self-hosting-with-pocketbase.md)).
The owner is a senior C#/.NET engineer who is choosing Rust deliberately, so
explain Rust-specific idioms (ownership, lifetimes, async runtimes, crate
choices) briefly in PRs where they aren't obvious.

## Commands

| Area | Command (run from the folder) |
|------|-------------------------------|
| Rust workers (`workers/`) | `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Web (`web/`) | `pnpm install`, `pnpm lint`, `pnpm check`, `pnpm test`, `pnpm build` (`pnpm format` to fix formatting); `pnpm test:e2e` against a running PocketBase |
| PocketBase (repo root) | `./pocketbase/dev.sh` (pinned version, serves `web/build`) |
| Docs (repo root) | `npx markdownlint-cli2 "**/*.md"` |

CI (`.github/workflows/ci.yml`, `docs.yml`) runs all of these on every PR.

## Before asking for review

- Re-read the requirement and plan step and check every acceptance criterion
  claimed by the PR is actually covered by a test.
- Run the full build, tests and formatters locally.
- Fill in the PR template completely.
