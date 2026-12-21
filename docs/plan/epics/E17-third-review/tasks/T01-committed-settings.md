---
id: T01
epic: E17
title: install only the committed kit settings
status: completed
issue: 68
branch: feature/68/committed-settings
pr: 71
---
## Goal
Installing the skill or setting up a project never carries over the local grants or private files of the kit checkout.

## Acceptance criteria
- E17-C1: With active grants in the kit checkout, a project set up from a copied install, a linked install or `--init` starts with every permission not granted.
- E17-C2: Of `.claude/`, only `settings.json` reaches the installed skill and the project.

## Out of scope
- Moving the grant state out of `.claude/settings.json` (why: a design change of its own)
