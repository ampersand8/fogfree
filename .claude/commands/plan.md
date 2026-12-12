---
description: Phase 3. Break an approved requirement + accepted ADRs into PR-sized steps.
argument-hint: <REQ-NNNN>
---
Write the implementation plan for $ARGUMENTS.

1. Check the requirement is Approved and the relevant ADRs are Accepted. If not, stop.
2. Create docs/plans/NNNN-<slug>.md (format in docs/plans/README.md).
3. Each step: one PR, < ~400 changed lines, names the acceptance criteria it covers
   and how it is tested. Walking skeleton first, then thicken.
4. Stop for review. After approval, create one GitHub issue per step.
