---
description: Phase 4. Implement one approved plan step as one PR.
argument-hint: <PLAN-NNNN step N>
---
Implement $ARGUMENTS.

1. Read the plan step, its requirement and ADRs. If the plan is not Approved, stop.
2. Create a branch for this step only.
3. Write tests first for the acceptance criteria the step covers; reference their ids.
4. Implement the minimum to pass. No scope beyond the step.
5. Run build, tests and linters. Fix failures.
6. Run /review on your own diff, fix findings, then open a PR using the template.
