# Security guideline

Scope: for now only my own code. No customer data is held. Customer data rules will be added when the first customer data arrives (section 5).

## 1. Secrets

- Keys, tokens, passwords and private keys **never** enter code or the repository.
- `.env` and similar files are in `.gitignore`. The repository contains only a `.env.example` with empty values.
- Secrets are read from environment variables or the system keychain.
- A secret scanner runs before commit (example: `gitleaks`). If there is a finding, the commit stops.
  ```
  gitleaks git --pre-commit --staged --no-banner     # before 8.19: gitleaks protect --staged
  ```
- Two commands in `.devflow/qa.conf`: `SECRETS_STAGED_CMD` scans what is being committed (every commit), `SECRETS_CMD` scans the whole history (full QA). If the first is empty, `pre-commit` runs `SECRETS_CMD`; a scan of the history does not see the staged content, so set both.
- The pre-commit scan is enforced with a git hook (`.devflow/scripts/hooks/pre-commit`, `.devflow/scripts/install-hooks.sh`).
- A built-in privacy scan runs next to it and needs no tool: it stops added lines with a local home path (it contains the user name), a personal e-mail address (Gmail, Outlook, iCloud, ...) or a private key. It shows the file and line, never the value. Write a placeholder such as `<name>`; real exceptions go into `PRIVACY_ALLOW` in `.devflow/qa.conf`, with the user's agreement.
- `gh` and `glab` credentials stay in the tools' own keychain; tokens are not copied into code, scripts or `.env` files.
- A secret that has once gone to the remote repository is **considered burned.** Deleting it is not enough: revoke it immediately and generate a new one. Then consider cleaning the history.

## 2. Dependencies

- Dependency versions are pinned (the lock file is in the repository).
- A known-vulnerability scan runs **at the end of every epic as a step of full QA.** Example tools: `osv-scanner`, `pip-audit`, `npm audit`, `mvn dependency-check`.
- If there is a high or critical vulnerability the epic does not close; it is either updated or accepted with a justification written in the sub-task's Notes and in the closing PR description.
- When adding a new dependency, check its maintenance status and license.

## 3. What is given to the AI assistant

- Real keys, private keys, passwords and tokens are not pasted to the assistant.
- If needed, example values or placeholders are used.
- The assistant does not read or print files containing secrets (`.env`, key files).
- If the assistant sees a secret, it reports it and prevents it from entering a commit.

## 4. Checklist

- [ ] `.gitignore` covers secret files
- [ ] `.env.example` exists, no real values
- [ ] Pre-commit secret scan is on
- [ ] Dependency scan runs in full QA
- [ ] No open findings at epic end, or they are justified

## 5. To be added later

When customer data arrives, the following will be added to this guideline: data classification, a rule against giving personal data to the assistant, retention and deletion policy, access permissions.

## 6. Instructions for Claude

- Do not write real secrets into code, tests, examples or commands; use placeholders.
- Run the secret scan before commit; if there is a finding, stop and report it.
- Add the dependency scan result to the full QA report.
- If you notice a secret has gone into the repository, tell the user immediately and say it must be revoked.

Related: [General QA standard](../qa/general-qa-standard.md) (the dependency scan is part of full QA), [Git workflow](../workflow/git-workflow.md).
