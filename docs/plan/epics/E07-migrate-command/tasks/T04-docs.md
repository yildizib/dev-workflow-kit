---
id: T04
epic: E07
title: Documentation and small fixes
status: completed
issue: 24
branch: feature/24/migrate-docs
pr: 29
---
## Goal
The documentation names `migrate`, and the small leftovers found on the way are fixed.

## Acceptance criteria
- E07-C18: README (English and Turkish part), the skill description and the `/devflow init` section name `migrate` for projects under way.
- E07-C19: `install-skill.sh` does not copy `__pycache__` folders into the installed skill.
- E07-C20: `VERSION` is bumped and the installed skill can be updated to it.

## Out of scope
- Anything else found later (why: new issue)
