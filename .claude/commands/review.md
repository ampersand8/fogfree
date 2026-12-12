---
description: Phase 5. Review a diff or PR against the spec, plan and CLAUDE.md.
argument-hint: <PR number or branch, optional>
---
Review $ARGUMENTS (default: the current branch's diff against main).

Check, and report findings by severity:

1. Every acceptance criterion the PR claims is covered by a test that would fail without the change.
2. No scope beyond the plan step; no undocumented decisions (needs an ADR?).
3. Correctness, error handling at data-source boundaries, and security (secrets, input from webcams/APIs).
4. CLAUDE.md conventions and the PR template are followed.
Do not approve or merge.
