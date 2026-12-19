# Epic QA Gate trial results

To find out whether the skill really works, it was tried over 20 iterations on a small example project. Short answer: the process works mechanically, 11 of the 11 seeded bugs were caught and none was left until the end. But this is a toy project; the real size of the time savings must be measured on a real project.

## What was tried

- **Project:** a small end-to-end encrypted messaging system (Python, server, client, SQLite, contract schema). The cryptography is toy-level, with no security claims.
- **20 iterations**, each one a sub-task (key registration, end-to-end encryption, read receipt, pagination, limit, authorization, TTL and others). 4 epics of 5 iterations each.
- **11 seeded bugs**, of different classes: unused import, forgotten commit (twice), mock drift, missing HTTP method on the server, fixed nonce, boundary value, pagination cursor, limit kept under the wrong key, authorization bypass on GET, TTL unit error.
- **Two methods compared:**
  1. *Baseline:* full QA on every iteration, fix immediately if a bug is found.
  2. *Skill:* only the quick layer on every iteration (format, import, unit, mock, contract). When an epic ends, the code is tagged and frozen into a separate directory, and full QA runs in the background; work on the next iterations continues in the main directory. If the report is red, the bugs are fixed. At the end, full QA runs again.

## Results

| Measure | Baseline | Skill |
|---|---|---|
| Bugs caught | 11 / 11 | 11 / 11 |
| Bugs left until the end | 0 | 0 |
| Unexpected alarms | 0 | 0 |
| Time you wait (total) | 32.9 s | 9.3 s |
| Time running in the background | 0 | 4.1 s |
| Duration of a single run | 1.07 s (full QA) | 0.32 s (quick layer) |

With the skill, waiting time dropped about 3.6 times. This ratio comes from full QA taking only one second in this small project. In a real project where full QA takes minutes or hours, the gain would be much larger. But the reverse also holds: if the quick layer is not fast enough, the gain shrinks.

## Where the bugs were caught

"Delay" is the difference between the iteration in which the bug was introduced and the iteration in which it was caught. Bugs caught in the quick layer have 0 delay; those caught at the epic gate wait for the end of the epic.

| Bug no | Bug | Baseline | Skill: where | Skill: when | Delay (iterations) |
|---|---|---|---|---|---|
| 3 | Commit forgotten when adding a record | iteration 4 | epic gate | iteration 5 | 2 |
| 4 | Unused import | iteration 4 | quick layer | iteration 4 | 0 |
| 6 | Mock returns a numeric id instead of the string in the schema | iteration 6 | quick layer | iteration 6 | 0 |
| 8 | PUT method missing on the real server | iteration 8 | epic gate | iteration 10 | 2 |
| 10 | Client uses a fixed nonce | iteration 10 | quick layer | iteration 10 | 0 |
| 12 | Commit forgotten on read receipt | iteration 12 | epic gate | iteration 15 | 3 |
| 14 | Wrong boundary value on the size limit | iteration 14 | epic gate | iteration 15 | 1 |
| 15 | Pagination cursor skips a message | iteration 15 | epic gate | iteration 15 | 0 |
| 16 | Limit kept per path instead of per sender | iteration 16 | epic gate | iteration 20 | 4 |
| 18 | No authorization check on GET requests | iteration 18 | epic gate | iteration 20 | 2 |
| 19 | Milliseconds and seconds mixed up in TTL calculation | iteration 19 | quick layer | iteration 19 | 0 |

- The quick layer caught 4 bugs, the epic gate caught 7. So the quick layer alone was not enough: more than half of the bugs were left to the epic gate. Without the epic gate these 7 bugs would have remained until the end.
- Bugs caught at the epic gate surfaced on average 2.0 iterations, at most 4 iterations late. In 5-iteration epics this was an acceptable cost of going back.
- At each gate the main directory had advanced a few iterations (results were read at iterations 7, 13, 18, 20), but each time the report belonged to the tagged code. The frozen copy rule worked.

## Takeaways

1. **The gates are really needed.** Bugs such as a forgotten commit or a missing HTTP method are visible only with a real server and a separate database connection. Quick tests with mocks cannot see them.
2. **The contract test worked.** It caught drift such as a mock returning a number instead of a string within the sub-task, with 0 delay.
3. **Move cheap tests to the quick layer.** Most bugs caught at the epic gate (boundary value, walking all pages of a pagination, persistence check with a second connection, per-user limit, authorization on GET) could also have been caught by tests that take seconds. The rule "classify tests by cost, not by type" was added to the skill.
4. **Freezing is essential in background QA.** Running the test on its own tagged copy while the main directory moves on kept the results from getting mixed up.

## Limits

- I seeded the bugs and I wrote the tests. In real life there will be bugs you do not know about; this trial verifies the mechanics of the process, it does not measure how many unknown bugs it will find.
- Which layer caught which bug depends on my test-writing choices. With different tests the result would change.
- A single run, no repetition. The times belong to this machine and a small project.
- A small project and a single language (Python). Mobile screen tests and real push notifications were not tried.

## Changes made to the skill

- Added the rule that tests are classified by cost, not by type, and a list of cheap tests.
- Added a summary of the trial results.
- Added a link to the general QA standard.
