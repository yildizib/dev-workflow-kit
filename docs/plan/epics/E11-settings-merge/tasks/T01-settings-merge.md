---
id: T01
epic: E11
title: merge settings.json in migrate
status: completed
issue: 39
branch: feature/39/settings-merge
pr: 44
---
## Goal
Make `devflow.sh migrate` add the kit entries to an existing `.claude/settings.json` instead of leaving it for a manual merge.

## Acceptance criteria
- E11-C1: With `--apply`, an existing settings.json is not overwritten: the kit `permissions.ask` and `deny` rules and `hooks` entries are added, without duplicates.
- E11-C2: Every rule, hook and other key the project had stays.
- E11-C3: Invalid JSON in settings.json stops with an error and writes nothing.
- E11-C4: The dry run lists what would be added; `--apply` writes it.
- E11-C5: Both scopes (`all`, `kit`) merge the same way, and the manual-merge ATTENTION line is gone when the guards are present.
- E11-C6: The skill and README describe the merge.
