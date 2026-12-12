# fogfree

A web app that shows a map of Switzerland with the places that are **free of fog
right now and over the next 24 hours**. Current conditions come from public
webcams, and the outlook comes from MeteoSwiss numerical weather forecasts.

> Status: **Implementing PLAN-0001** (see `docs/plans/`).

## How this project is built

fogfree is developed with an explicit, document-driven AI-assisted SDLC instead
of ad-hoc prompting. Every change moves through the same phases, and each phase
leaves a reviewable artifact in the repo:

| Phase | Artifact | Where |
|-------|----------|-------|
| 1. Specify | Requirements (user stories + acceptance criteria) | `docs/requirements/` |
| 2. Design | Architecture Decision Records | `docs/adr/` |
| 3. Plan | Implementation plan, split into small PRs | `docs/plans/` |
| 4. Implement | Code + tests, one plan step per PR | `src/`, `tests/` |
| 5. Review | PR review against the spec and plan | GitHub PRs |

See [docs/sdlc.md](docs/sdlc.md) for the full workflow and
[CLAUDE.md](CLAUDE.md) for the rules the AI assistant follows.

## Configuration

Secrets are passed as environment variables only; see
[workers/README.md](workers/README.md) (`FOGFREE_PB_URL`, `FOGFREE_PB_EMAIL`,
`FOGFREE_PB_PASSWORD`).

## Deployment

See [docs/deploy.md](docs/deploy.md): systemd units, install script and
backups in `deploy/`.

## Repository layout

```text
docs/
  sdlc.md            the development process
  requirements/      what we build and why (one file per feature or epic)
  adr/               architecture decisions (why we built it this way)
  plans/             implementation plans derived from requirements + ADRs
  research/          notes on data sources and prior art
workers/             Rust workers (Cargo workspace)
web/                 SvelteKit frontend
pocketbase/          pinned PocketBase, migrations, dev script
deploy/              build/install/backup scripts and systemd units
.claude/commands/    slash commands for each SDLC phase
.github/             issue/PR templates and CI
```
