# Development process (AI-assisted SDLC)

The goal is to get the speed of AI-assisted development without "vibe coding":
the human owns **what** and **why**, the AI drafts, and every step produces a
small artifact that a human reviews and approves before the next step starts.

## Roles

- **Product owner and reviewer (Simon):** decides scope, answers open questions,
  approves each gate, merges PRs.
- **AI assistant (Claude):** researches, drafts specs, ADRs and plans, writes
  code and tests, and reviews its own work against the spec before asking for
  human review.

## Phases and gates

```text
 Issue ──► 1 Specify ──► 2 Design ──► 3 Plan ──► 4 Implement ──► 5 Review ──► merge
              │ gate         │ gate       │ gate        │               │ gate
          REQ approved   ADR accepted  plan approved  CI green     human approval
```

### 1. Specify (`/spec`)

- Input: a GitHub issue or a conversation.
- Output: `docs/requirements/NNNN-<slug>.md` using the
  [template](requirements/0000-template.md): problem, user stories, acceptance
  criteria (Given/When/Then), non-functional requirements, out of scope, and
  **open questions**.
- Gate: no open questions marked *blocking*; status set to `Approved`.

### 2. Design (`/design`)

- Input: an approved requirement.
- Output: one ADR per significant decision in `docs/adr/` using the
  [template](adr/0000-template.md). An ADR lists the options considered, the
  decision, and its consequences.
- Gate: ADR status `Accepted`. Superseding a decision means a new ADR, never
  rewriting an old one.

### 3. Plan (`/plan`)

- Input: approved requirement + accepted ADRs.
- Output: `docs/plans/NNNN-<slug>.md`: an ordered list of small steps. Each step
  is one PR (ideally < 400 changed lines), names the acceptance criteria it
  covers, and says how it is tested.
- Gate: plan approved. Each step becomes a GitHub issue.

### 4. Implement (`/implement`)

- One plan step per branch and PR. Tests first where practical.
- The PR description links the requirement, ADRs and plan step, and lists which
  acceptance criteria are now covered.
- Gate: CI green (build, tests, lint, format).

### 5. Review (`/review`)

- The AI first reviews its own diff against the spec, plan and CLAUDE.md rules
  and fixes what it finds.
- Then a human review. Feedback that changes scope goes back to phase 1, not
  into the PR.

## Traceability

Every acceptance criterion has an id (e.g. `REQ-0001/AC-03`). Tests reference
the ids they cover (in the test name or a comment, e.g. `// covers: REQ-0001/AC-03`), and PRs
list them. This lets us answer "is this requirement done?" from the repo alone.

## Changing course

Learning something that invalidates a decision is normal. When it happens, stop,
update the requirement or write a superseding ADR, get it approved, and then
continue. Code never silently diverges from the docs.
