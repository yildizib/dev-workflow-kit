# Project profile

Fill this in for every new project. It belongs to the project: `/devflow update` never overwrites it. `AGENTS.md` points here, and the assistant reads the provider (`gh` or `glab`) and the commands from it.

```
Project:
Language and tools:
Repo provider (GitHub: gh CLI | GitLab: glab):
Mobile project (yes/no):
Risk level (low/medium/high):
Maximum epic duration:
Critical core (tested on every change):
Setup command (installs dependencies; full QA runs it first, SETUP_CMD):
Static check command:
Format command:
Method to find affected modules (dependency graph):
Build command for affected modules:
Targeted test command:
Quick layer command (.devflow/scripts/quick.sh, reads qa.conf):
Contract test command:
Full QA command (.devflow/scripts/full_qa.sh --freeze <epic>):
Secret scan command:
Dependency scan command:
Smoke test scenario:
Definition of done for the first release (N scenarios):
```
