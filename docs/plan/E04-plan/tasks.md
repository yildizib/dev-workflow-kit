# E04 plan: tasks

## T01 plan-check
status: completed | issue: github#138 | branch: feature/E04-T01-plan-check | pr: #146 (3905c4d) | depends: none
Goal: `devflow plan check` finds what is wrong in `docs/plan/plan.md`.
- [ ] E04-T01-C1: A wrong or repeated ID, a wrong name, an epic without goal or out of scope, and a release without its must-have list are each named with their line.
- [ ] E04-T01-C2: A dependency on an epic that does not exist, or one that forms a cycle, is refused, and the message shows the cycle.
- [ ] E04-T01-C3: All mistakes are reported in one run; a project without a plan passes, and the output says that there is none.
Out of scope: the other documents (T02), the tasks of an epic (T03)
Documents: README (plan), `AGENTS.md` (the reference to the open epic)

## T02 document-check
status: completed | issue: github#139 | branch: feature/E04-T02-document-check | pr: #147 (a0f3ac3) | depends: T01
Goal: `devflow plan check` also reads the documents the plan stands on.
- [ ] E04-T02-C1: Coding standards that name a decision record which is missing, replaced or not accepted are refused.
- [ ] E04-T02-C2: A reference in `AGENTS.md` to a file that does not exist is refused; `docs/session.md` is excepted.
Out of scope: what the documents say
Documents: README (plan)

## T03 epic-check
status: completed | issue: github#140 | branch: feature/E04-T03-epic-check | pr: #148 (8aa598b) | depends: T01
Goal: `devflow epic check` finds what is wrong in `epic.md` and `tasks.md` of the open epic.
- [ ] E04-T03-C1: A task without goal, criteria, out of scope or documents, and a criterion whose ID does not belong to its task, are each named with their line.
- [ ] E04-T03-C2: A dependency on a task that does not exist, or one that forms a cycle, is refused.
- [ ] E04-T03-C3: An `epic.md` without goal, out of scope or epic criteria is refused, and so is one that disagrees with `plan.md` about the name.
Out of scope: starting the epic (E05)
Documents: README (plan)

## T04 docs-push
status: completed | issue: github#141 | branch: feature/E04-T04-docs-push | pr: #149 (57a98f5) | depends: T02, T03
Goal: A `docs/` branch with a broken plan is not pushed.
- [ ] E04-T04-C1: A push of a `docs/` branch runs the plan check on the pushed commit, not on the working copy, and a mistake stops it.
Out of scope: the other branches
Documents: README (hook)

## T05 product
status: completed | issue: github#142 | branch: feature/E04-T05-product | pr: #150 (1b63b82) | depends: none
Goal: `devflow product` creates and checks `docs/product.md`.
- [ ] E04-T05-C1: `product start` writes the file with a heading and a question for every part of 6.1, and never overwrites one that exists.
- [ ] E04-T05-C2: `product check` names every part that is still empty; only a complete file can be recorded as approved.
Out of scope: judging the answers
Documents: README (plan)

## T06 brainstorm
status: completed | issue: github#143 | branch: feature/E04-T06-brainstorm | pr: #151 (a3dba1f) | depends: none
Goal: `devflow brainstorm` keeps one file per topic.
- [ ] E04-T06-C1: `new` creates `docs/brainstorm/<date>-<topic>.md` with its parts, and `list` shows the open and the closed topics.
- [ ] E04-T06-C2: `close` demands either the IDs of epics that are in the plan or a reason for dropping it, and refuses while open questions are left.
Out of scope: writing the epics into the plan
Documents: README (plan)

## T07 plan-new
status: completed | issue: github#144 | branch: feature/E04-T07-plan-new | pr: #152 (df935d0) | depends: T02, T05
Goal: `devflow plan new` starts the plan, and `devflow plan show` shows it.
- [ ] E04-T07-C1: `plan new` is refused until the product is approved; then it writes a plan whose first epic is the skeleton.
- [ ] E04-T07-C2: Only a plan that passes the check can be recorded as approved.
- [ ] E04-T07-C3: `plan show` lists the releases with their epics, status and dependencies.
Out of scope: starting an epic (E05)
Documents: README (plan)

## T08 plan-change
status: completed | issue: github#145 | branch: feature/E04-T08-plan-change | pr: #153 (a670b05) | depends: T07
Goal: `devflow plan change` makes a change of an accepted plan visible and records it.
- [ ] E04-T08-C1: It shows what differs from the plan on `develop` and which epics depend on it, and records the change with date and reason only once it is approved.
- [ ] E04-T08-C2: A change of a completed or cancelled epic is refused.
- [ ] E04-T08-C3: `plan check` refuses an accepted plan that was changed without a record.
Out of scope: changes of the open epic (`epic update`, E05)
Documents: README (plan)

## T09 review-corrections
status: completed | issue: github#154 | branch: feature/E04-T09-review-corrections | pr: #155 (50b4a77) | depends: T08
Goal: The two findings of the epic review are corrected.
- [ ] E04-T09-C1: Every command between `product start` and the accepted plan names the next step, also `brainstorm close` and its refusal without a plan.
- [ ] E04-T09-C2: `plan check` refuses when the approved plan is no longer there.
Out of scope: a second change of an epic after its record on the same branch
Documents: README (plan)
