# ADR-0001: Record architecture decisions and follow a gated AI-assisted SDLC

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related:** docs/sdlc.md

## Context

fogfree is built with heavy AI assistance. Without structure, AI-generated code
drifts from intent, decisions get lost in chat history, and changes become hard
to review.

## Options considered

1. **Ad-hoc prompting ("vibe coding").** Fast to start, but unreviewable and
   hard to change later.
2. **Lightweight gated process with docs-as-code.** Requirements, ADRs and plans
   live in the repo; each phase is reviewed as a PR.
3. **Full ticket-based process in an external tool.** More overhead than a
   one-person project needs, and the AI can't read it as easily as the repo.

## Decision

We use option 2, as described in `docs/sdlc.md`, with ADRs in the format of
`docs/adr/0000-template.md`.

## Consequences

- Every non-trivial change starts with a short document, which costs a little
  time up front.
- The repo is self-describing: a new session (human or AI) can pick up work by
  reading `CLAUDE.md` and `docs/`.
