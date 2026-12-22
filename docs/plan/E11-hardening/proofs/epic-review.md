# E11 hardening: review of the epic

## Review

Recorded by `devflow epic review` on 2026-12-22. It is a second look, not proof.

Reviewed code: a42878a1a3e4a9e042c6c2939292ae5644a28ae5

- debt: epic cancel deletes branches best effort: a failed delete is reported and the rest goes on, and the epic branch on the remote is deleted before the docs branch has reached develop
- debt: devflow status shows the last background epic verify result without saying whether it is for the code of now
- debt: devflow sync push does not close the GitHub issues of tasks that are completed in the plan when their issues were opened by that same push (E11 T01 to T05, github#211 to #215); sync status shows the difference and nothing takes it over
