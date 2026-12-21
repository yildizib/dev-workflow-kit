---
id: T02
epic: E14
title: file-to-test mapping with full fallback
status: completed
issue: 51
branch: feature/51/test-mapping
pr: 55
---
## Goal
file-to-test mapping with full fallback.

## Acceptance criteria
- E14-C2: A mapped change runs only its tests; an unmapped file, qa.conf, quick.sh or the shared test base runs the full suite.
- E14-C4: The epic gate still runs the full suite.
