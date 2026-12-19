---
id: T02
epic: E07
title: Skeleton without blocking open work
status: completed
issue: 22
branch: feature/22/migrate-skeleton
pr: 27
---
## Goal
`migrate --apply` adds the kit skeleton to a project under way, without blocking its open work.

## Acceptance criteria
- E07-C6: `migrate --apply` adds the skeleton the way `init` does and never overwrites an existing file.
- E07-C7: The git hooks are installed only when no local branch breaks the naming rule; otherwise it says which branches block and does not install them.
- E07-C8: A missing `develop` is reported as ATTENTION and not created.
- E07-C9: Running it twice changes nothing the second time.
- E07-C10: In a project that already has `.devflow/` it refuses and points to `update`.

## Out of scope
- Renaming branches (why: needs the user's approval for each, done in T03)
- Converting the plan (why: T03)
