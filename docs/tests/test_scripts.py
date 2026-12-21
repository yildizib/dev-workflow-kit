"""Tests for the kit's own scripts (standard library only).

Run from the repository root:  python3 -m unittest discover -s docs/tests
Every test works in a temporary directory; nothing outside it is touched.
"""
import atexit, hashlib, importlib.util, json, os, re, shutil, subprocess, sys, tempfile, time, unittest

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def _without_active_grants(repo):
    """Grants (grants.py) rewrite the working copy of .claude/settings.json, and the guard and the kit scripts read it.
    When it differs from the index, the tests run on a copy of the tree that has the indexed settings (E14-C3)."""
    if subprocess.run(["git", "-C", repo, "diff", "--quiet", "--", ".claude/settings.json"],
                      stderr=subprocess.DEVNULL).returncode != 1:
        return repo
    shown = subprocess.run(["git", "-C", repo, "show", ":.claude/settings.json"], stdout=subprocess.PIPE,
                           stderr=subprocess.DEVNULL, text=True)
    if shown.returncode != 0:
        return repo
    holder = tempfile.mkdtemp(prefix="devflow-kit-")
    atexit.register(shutil.rmtree, holder, ignore_errors=True)
    copy = os.path.join(holder, "kit")
    shutil.copytree(repo, copy, ignore=shutil.ignore_patterns(".git", "worktrees", "__pycache__", ".pytest_cache", "tmp"))
    with open(os.path.join(copy, ".claude", "settings.json"), "w", encoding="utf-8") as f:
        f.write(shown.stdout)
    return copy


REPO = _without_active_grants(REPO)
GUARD = os.path.join(REPO, ".devflow", "scripts", "hooks", "claude-guard.py")
DEVFLOW = os.path.join(REPO, "docs", "skills", "devflow", "scripts", "devflow.sh")
INSTALLER = os.path.join(REPO, "docs", "install-skill.sh")


def repo_text(*parts):
    with open(os.path.join(REPO, *parts), encoding="utf-8") as f:
        return f.read()


def read_file(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def committed_text(rel, root=None):
    """A file as git has it in the index, so the grants that are active in the working tree (they rewrite
    .claude/settings.json) do not change what a test sees. Falls back to the file outside a git checkout."""
    root = root or REPO
    r = subprocess.run(["git", "-C", root, "show", ":" + rel], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    if r.returncode == 0:
        return r.stdout
    return read_file(os.path.join(root, rel))


def kit_settings_json():
    return json.loads(committed_text(".claude/settings.json"))


def markdown_files():
    found = [os.path.join(REPO, "README.md"), os.path.join(REPO, "AGENTS.md")]
    for top in ("docs", ".devflow"):
        for d, _, files in os.walk(os.path.join(REPO, top)):
            found += [os.path.join(d, f) for f in files if f.endswith(".md")]
    return found


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = os.path.realpath(tempfile.mkdtemp(prefix="devflow-test-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")
                    and k not in ("TEST_DIRS", "CLAUDECODE", "AI_AGENT", "AI_MODEL", "CLAUDE_EFFORT", "EPIC", "EPIC_COMMITS",
                                  "QUICK_ALL", "CHANGED_FILES", "CHANGED_SH", "CHANGED_PY")}
        self.env.update(
            HOME=self.tmp, GIT_CONFIG_NOSYSTEM="1",
            GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.com",
            GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.com")

    def path(self, *parts):
        return os.path.join(self.tmp, *parts)

    def run_cmd(self, *cmd, cwd=None, check=False, stdin=None):
        r = subprocess.run(cmd, cwd=cwd or self.tmp, env=self.env, input=stdin, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if check and r.returncode != 0:
            self.fail("%s failed (%d):\n%s" % (cmd, r.returncode, r.stdout))
        return r

    def git(self, *args, cwd=None):
        return self.run_cmd("git", *args, cwd=cwd, check=True).stdout.strip()

    def write(self, rel, text):
        p = self.path(rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return p

    def read(self, rel):
        with open(self.path(rel), encoding="utf-8") as f:
            return f.read()

    def project(self, name, branch="main"):
        """A git repository with the kit's scripts and one commit."""
        p = self.path(name)
        os.makedirs(p)
        shutil.copytree(os.path.join(REPO, ".devflow", "scripts"), os.path.join(p, ".devflow", "scripts"),
                        ignore=shutil.ignore_patterns("__pycache__"))
        shutil.copy(os.path.join(REPO, ".devflow", "templates", "qa.conf"), os.path.join(p, ".devflow", "qa.conf"))
        self.git("init", "-q", "-b", branch, ".", cwd=p)
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "init", cwd=p)
        return p

    def set_conf(self, name, **values):
        with open(self.path(name, ".devflow", "qa.conf"), "a", encoding="utf-8") as f:
            for k, v in values.items():
                f.write('%s="%s"\n' % (k, v))


class GuardTest(Base):
    def setUp(self):
        super().setUp()
        self.main = self.path("main")
        self.git("init", "-q", "-b", "main", self.main)
        self.git("commit", "-q", "--allow-empty", "-m", "init", cwd=self.main)
        self.feature = self.path("feature")
        self.git("worktree", "add", "-q", "-b", "feature/1/a", self.feature, cwd=self.main)

    def guard(self, command, cwd):
        payload = json.dumps({"cwd": cwd, "tool_input": {"command": command}})
        return self.run_cmd(sys.executable, GUARD, stdin=payload)

    def assertBlocked(self, command, cwd=None):
        r = self.guard(command, cwd or self.feature)
        self.assertEqual(r.returncode, 2, "should be blocked: %s\n%s" % (command, r.stdout))

    def assertAllowed(self, command, cwd=None):
        r = self.guard(command, cwd or self.feature)
        self.assertEqual(r.returncode, 0, "should be allowed: %s\n%s" % (command, r.stdout))
        return r.stdout

    def test_commit_on_main_is_blocked_in_every_form(self):
        for c in ("git commit -m x", "(git commit -m x)", "FOO=1 git commit -m x",
                  "if true; then git commit -m x; fi", "echo a && git merge x", "echo a\ngit rebase x",
                  "env A=1 git commit -m x", "bash -c 'git commit -m x'", 'echo "$(git commit -m x)"',
                  "git -c a=b commit -m x", "/usr/bin/git commit -m x"):
            with self.subTest(c):
                self.assertBlocked(c, self.main)

    def test_branch_is_read_from_the_directory_the_command_runs_in(self):
        self.assertAllowed("git commit -m x", self.feature)
        self.assertAllowed("cd %s && git commit -m x" % self.feature, self.main)
        self.assertAllowed("git -C %s commit -m x" % self.feature, self.main)
        self.assertBlocked("cd %s && git commit -m x" % self.main, self.feature)
        self.assertBlocked("git -C %s commit -m x" % self.main, self.feature)

    def test_E12_C2_a_cd_in_a_subshell_does_not_leak_out(self):
        self.assertAllowed("(cd %s); git commit -m x" % self.main, self.feature)
        self.assertAllowed("(cd %s && ls) && git commit -m x" % self.main, self.feature)
        self.assertBlocked("(cd %s); git commit -m x" % self.feature, self.main)
        self.assertBlocked("(cd %s; git commit -m x)" % self.main, self.feature)
        self.assertAllowed("x=$(cd %s && pwd); git commit -m x" % self.main, self.feature)

    def test_E12_C5_backticks_are_data_in_single_quotes_and_heredocs_but_run_in_double_quotes(self):
        self.assertAllowed("echo 'a `git commit -m x` b'", self.main)
        self.assertAllowed("cat <<'EOF'\nuse `git commit -m x`\nEOF", self.main)
        self.assertAllowed("echo \"it's \\`git commit -m x\\`\"", self.main)
        self.assertBlocked("echo \"run `git commit -m x`\"", self.main)

    def test_branch_switch_earlier_in_the_same_command_counts(self):
        self.assertAllowed("git switch -c feature/2/b && git commit -m x", self.main)
        self.assertBlocked("git switch main && git commit -m x", self.feature)
        self.assertBlocked("git checkout README.md && git commit -m x", self.main)

    def test_push_to_main_is_blocked_in_every_form(self):
        for c in ("git push origin main", "git -c a=b push origin main", "git push origin HEAD:main",
                  "git push origin HEAD:refs/heads/develop", "git push origin --delete main",
                  "git push origin :main", "git push --all", "git push --mirror"):
            with self.subTest(c):
                self.assertBlocked(c)
        self.assertBlocked("git push", self.main)
        self.assertBlocked("git push origin HEAD", self.main)

    def test_force_push_is_blocked_in_every_form(self):
        for c in ("git push --force origin x", "git -c a=b push --force origin x", "git push -f",
                  "git push -uf origin x", "git push origin +x", "git push --force-with-lease"):
            with self.subTest(c):
                self.assertBlocked(c)

    def test_allowed_push_asks_the_user(self):
        for c in ("git push -u origin feature/1/a", "git -c a=b push origin feature/1/a",
                  "git push origin feature/1/main"):
            with self.subTest(c):
                self.assertIn('"ask"', self.assertAllowed(c))

    def test_E08_C9_main_develop_and_gh_pages_are_never_deleted_or_pushed_to(self):
        for b in ("main", "develop", "gh-pages"):
            for c in ("git push origin %s", "git push origin HEAD:%s", "git push origin HEAD:refs/heads/%s",
                      "git push origin --delete %s", "git push --delete origin %s", "git push origin :%s",
                      "git branch -d %s", "git branch -D %s", "git branch --delete --force %s",
                      "git branch -m %s other", "git branch -M %s other", "git update-ref -d refs/heads/%s",
                      "gh api -X DELETE repos/o/r/git/refs/heads/%s", "gh api --method DELETE repos/o/r/git/refs/heads/%s"):
                with self.subTest(c % b):
                    self.assertBlocked(c % b)
        self.assertAllowed("git branch -d feature/1/old")
        self.assertIn('"ask"', self.assertAllowed("git push origin --delete feature/1/old"))

    def test_E08_C9_no_direct_commit_on_gh_pages(self):
        pages = self.path("pages")
        self.git("worktree", "add", "-q", "-b", "gh-pages", pages, cwd=self.main)
        for c in ("git commit -m x", "git merge feature/1/a", "git cherry-pick HEAD"):
            with self.subTest(c):
                self.assertBlocked(c, pages)

    def test_skipping_hooks_is_blocked(self):
        for c in ("git commit --no-verify -m x", "git commit -n -m x", "git commit -anm x",
                  "git push --no-verify origin x", "git -c core.hooksPath=/dev/null commit -m x"):
            with self.subTest(c):
                self.assertBlocked(c)

    def test_text_that_only_mentions_git_is_not_a_command(self):
        for c in ("git merge-base a b", "echo 'git commit on main'",
                  "gh pr create --body 'git hooks: --no-verify is blocked'",
                  "cat > f <<'EOF'\ngit commit --no-verify\ngit push origin main\nEOF",
                  "git log --grep commit -n 3"):
            with self.subTest(c):
                self.assertAllowed(c, self.main)
        self.assertAllowed("git commit -m 'explain --no-verify and -n'")
        self.assertAllowed("git commit -m 'develop; git push origin main'")

    def test_heredoc_fed_to_a_shell_is_checked(self):
        self.assertBlocked("bash <<'EOF'\ngit push origin main\nEOF")

    def test_branch_names(self):
        self.assertBlocked("git switch -c bad-name")
        self.assertBlocked("git -c a=b checkout -b bad-name")
        self.assertAllowed("git switch -c feature/3/ok")


    def test_E02_C6_branch_names_follow_one_rule(self):
        for name in ("feature/3/Bad_Name", "feature/3/", "feature/x/name", "hotfix/4", "release/x", "wip/3/name"):
            with self.subTest(name):
                self.assertBlocked("git switch -c " + name)
        for name in ("feature/5/ok-1", "hotfix/4/fix-login", "release/1.2.0"):
            with self.subTest(name):
                self.assertAllowed("git switch -c " + name)

    def test_E02_C16_gh_api_calls_that_change_data_ask_the_user(self):
        for c in ("gh api -X DELETE repos/o/r/git/refs/heads/x", "gh api --method=PATCH repos/o/r", "gh api repos/o/r -f a=b",
                  "gh api repos/o/r --input body.json", "gh api graphql -F query=@q.graphql"):
            with self.subTest(c):
                self.assertIn('"ask"', self.assertAllowed(c))
        self.assertEqual(self.assertAllowed("gh api repos/o/r/pulls").strip(), "")
        self.assertEqual(self.assertAllowed("gh api -X GET repos/o/r").strip(), "")

    def test_E02_C16_settings_ask_for_gh_and_glab_commands_that_write(self):
        ask = kit_settings_json()["permissions"]["ask"]
        for c in ("gh pr edit", "gh pr comment", "gh issue comment", "gh issue reopen", "glab mr update", "glab mr note",
                  "glab issue note", "glab issue reopen"):
            with self.subTest(c):
                self.assertIn("Bash(%s:*)" % c, ask)


    def test_E06_C7_turning_the_git_hooks_off_is_blocked(self):
        for c in ("git config core.hooksPath /dev/null", "git config --local core.hookspath x", "git config --unset core.hooksPath",
                  "git config set core.hooksPath x", "git config unset core.hooksPath", "git config core.hooksPath ''"):
            with self.subTest(c):
                self.assertBlocked(c)
        for c in ("git config core.hooksPath", "git config --get core.hooksPath", "git config get core.hooksPath",
                  "git config core.hooksPath .devflow/scripts/hooks", "git config user.name core.hooksPath"):
            with self.subTest(c):
                self.assertAllowed(c)

    def test_E06_C7_revert_and_am_count_as_commits(self):
        for c in ("git revert HEAD", "git am x.patch"):
            with self.subTest(c):
                self.assertBlocked(c, self.main)
                self.assertAllowed(c, self.feature)

    def test_E06_C7_wrapped_commands_are_looked_into(self):
        for c in ("timeout 60 git push --force origin x", "timeout -k 5 60 git push origin main", "sudo -u me git push origin main",
                  "nice -n 5 git push -f", "env -u FOO A=1 git push origin main", "echo main | xargs -n 1 git push origin main",
                  "timeout 60 bash -c 'git push origin main'"):
            with self.subTest(c):
                self.assertBlocked(c)
        for c in ("timeout 5 grep git push", "sudo -u git ls"):
            with self.subTest(c):
                self.assertEqual(self.assertAllowed(c, self.main), "")

    def test_E06_C7_first_commit_of_an_empty_repository_is_allowed(self):
        empty = self.path("empty")
        self.git("init", "-q", "-b", "main", empty)
        self.assertAllowed("git commit -m first", empty)
        self.assertBlocked("git commit -m second", self.main)

    def test_E06_C8_commands_that_change_the_remote_ask(self):
        for c in ("gh repo delete o/r --yes", "gh repo edit --default-branch main", "gh workflow run x", "gh secret set A",
                  "gh -R o/r label create x", "gh run cancel 5", "gh pr ready 5", "gh api repos/o/r/issues -ftitle=x",
                  "glab api -X POST projects", "glab api projects/1 -f a=b", "glab repo delete x", "glab mr approve 3",
                  "glab ci run", "timeout 60 gh repo delete o/r"):
            with self.subTest(c):
                self.assertIn('"ask"', self.assertAllowed(c))
        for c in ("gh pr list --search create", "gh pr view 5", "gh run watch 5", "gh repo view o/r", "gh repo clone o/r", "gh pr checks",
                  "gh release list", "gh search issues delete", "gh auth status", "gh secret list", "gh repo delete --help",
                  "glab api projects", "glab mr list", "glab ci status", "glab mr checkout 3"):
            with self.subTest(c):
                self.assertEqual(self.assertAllowed(c).strip(), "")

    def test_E06_C8_manual_answers_and_cleanup_ask(self):
        for c in ("python3 .devflow/scripts/verify.py approve E01-C3 yes", ".devflow/scripts/verify.py approve E01-C3 yes",
                  "/x/p/.devflow/scripts/cleanup.sh --apply", "bash /x/cleanup.sh --apply", "cd .devflow/scripts && ./cleanup.sh --apply"):
            with self.subTest(c):
                self.assertIn('"ask"', self.assertAllowed(c))
        for c in ("python3 .devflow/scripts/verify.py audit", ".devflow/scripts/cleanup.sh", "echo cleanup.sh --apply"):
            with self.subTest(c):
                self.assertEqual(self.assertAllowed(c).strip(), "")

    def test_E06_C8_editing_the_hooks_asks(self):
        ask = json.loads(repo_text(".claude", "settings.json"))["permissions"]["ask"]
        self.assertIn("Edit(/.devflow/scripts/hooks/**)", ask)

    def test_E06_C10_a_missing_guard_asks_instead_of_blocking(self):
        groups = json.loads(repo_text(".claude", "settings.json"))["hooks"]["PreToolUse"]
        command = [h["command"] for g in groups if g["matcher"] == "Bash" for h in g["hooks"]][0]
        payload = json.dumps({"cwd": self.main, "tool_input": {"command": "git commit -m x"}})
        self.env["CLAUDE_PROJECT_DIR"] = self.path("no guard here")
        r = self.run_cmd("sh", "-c", command, stdin=payload)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(json.loads(r.stdout)["hookSpecificOutput"]["permissionDecision"], "ask")
        self.env["CLAUDE_PROJECT_DIR"] = REPO
        self.assertEqual(self.run_cmd("sh", "-c", command, stdin=payload).returncode, 2)


    def after(self, command):
        settings = json.loads(repo_text(".claude", "settings.json"))["hooks"].get("PostToolUse", [])
        hooks = [h["command"] for g in settings if g["matcher"] == "Bash" for h in g["hooks"]]
        self.assertEqual(len(hooks), 1)
        self.env["CLAUDE_PROJECT_DIR"] = REPO
        payload = json.dumps({"hook_event_name": "PostToolUse", "cwd": self.main, "tool_input": {"command": command}})
        r = self.run_cmd("sh", "-c", hooks[0], stdin=payload)
        self.assertEqual(r.returncode, 0, r.stdout)
        return r.stdout

    def test_E06_C17_a_merge_reminds_of_the_cleanup(self):
        for c in ("gh pr merge 5 --squash --body-file m", "gh -R o/r pr merge 5", "glab mr merge 3", "timeout 60 gh pr merge 5"):
            with self.subTest(c):
                out = json.loads(self.after(c))["hookSpecificOutput"]
                self.assertEqual(out["hookEventName"], "PostToolUse")
                self.assertIn("cleanup.sh", out["additionalContext"])
        for c in ("gh pr view 5", "git push origin main", "echo gh pr merge 5", "git commit -m 'unbalanced"):
            with self.subTest(c):
                self.assertEqual(self.after(c).strip(), "")

    def test_E06_C17_a_missing_guard_gives_no_reminder_and_no_error(self):
        command = json.loads(repo_text(".claude", "settings.json"))["hooks"]["PostToolUse"][0]["hooks"][0]["command"]
        self.env["CLAUDE_PROJECT_DIR"] = self.path("no guard here")
        r = self.run_cmd("sh", "-c", command, stdin="{}")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, ""))


class SingleAgentTest(Base):
    def hook_for(self, tool):
        """Commands .claude/settings.json runs before the given tool."""
        groups = kit_settings_json()["hooks"]["PreToolUse"]
        return [h["command"] for g in groups if tool in g["matcher"].split("|") for h in g["hooks"]]

    def test_tools_that_start_agents_are_denied_with_a_warning(self):
        self.env["CLAUDE_PROJECT_DIR"] = REPO
        for tool in ("Agent", "Task", "Workflow"):
            with self.subTest(tool):
                commands = self.hook_for(tool)
                self.assertEqual(len(commands), 1)
                r = self.run_cmd("sh", "-c", commands[0], stdin=json.dumps({"tool_name": tool}), check=True)
                out = json.loads(r.stdout)
                self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")
                self.assertIn(tool, out["systemMessage"])

    def test_other_tools_are_not_affected(self):
        for tool in ("Bash", "Read", "TaskCreate"):
            self.assertFalse([c for c in self.hook_for(tool) if "single-agent" in c])


class HooksTest(Base):
    def test_secrets_scan_runs_on_a_detached_head(self):
        p = self.project("p")
        self.git("checkout", "-q", "--detach", cwd=p)
        self.set_conf("p", SECRETS_CMD="false")
        self.assertEqual(self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p).returncode, 1)


    def test_E02_C6_pre_commit_accepts_the_same_branch_names(self):
        p = self.project("p")
        for name, ok in (("feature/3/Bad_Name", False), ("feature/3/ok-1", True), ("hotfix/4/fix-login", True),
                         ("release/1.2.0", True), ("hotfix/four", False), ("wip/3/name", False)):
            with self.subTest(name):
                self.git("switch", "-q", "-C", name, cwd=p)
                self.assertEqual(self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p).returncode == 0, ok)

    def test_E02_C17_commit_msg_needs_the_issue_number_of_the_branch(self):
        p = self.project("p")
        msg = self.write("p/msg", "no number\n")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        r = self.run_cmd(".devflow/scripts/hooks/commit-msg", msg, cwd=p)
        self.assertEqual(r.returncode, 1)
        self.assertIn("#7", r.stdout)
        for text, rc in (("#7 ok\n", 0), ("fix #7\n", 0), ("#70 other issue\n", 1)):
            with self.subTest(text):
                self.write("p/msg", text)
                self.assertEqual(self.run_cmd(".devflow/scripts/hooks/commit-msg", msg, cwd=p).returncode, rc)
        self.git("switch", "-q", "main", cwd=p)
        self.write("p/msg", "no number\n")
        self.assertEqual(self.run_cmd(".devflow/scripts/hooks/commit-msg", msg, cwd=p).returncode, 0)

    def test_E02_C17_pre_push_blocks_main_and_develop_only(self):
        p = self.project("p")
        for ref, rc in (("refs/heads/main", 1), ("refs/heads/develop", 1), ("refs/heads/feature/1/x", 0), ("refs/tags/v1", 0)):
            with self.subTest(ref):
                r = self.run_cmd(".devflow/scripts/hooks/pre-push", "origin", "url", cwd=p, stdin="refs/heads/x a %s b\n" % ref)
                self.assertEqual(r.returncode, rc)


    def unborn(self, name, branch):
        """A repository without any commit, on the given branch."""
        p = self.path(name)
        os.makedirs(p)
        self.git("init", "-q", "-b", branch, ".", cwd=p)
        return p

    def test_E12_C1_the_branch_name_rule_applies_before_the_first_commit(self):
        hook = os.path.join(REPO, ".devflow", "scripts", "hooks", "pre-commit")
        p = self.unborn("u-bad", "wip/3/x")
        r = self.run_cmd(hook, cwd=p)
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("branch name violates", r.stdout)

    def test_E12_C1_commit_msg_needs_the_issue_number_before_the_first_commit(self):
        hook = os.path.join(REPO, ".devflow", "scripts", "hooks", "commit-msg")
        p = self.unborn("u-feature", "feature/7/x")
        msg = self.write("u-feature-msg", "no number\n")
        self.assertEqual(self.run_cmd(hook, msg, cwd=p).returncode, 1)
        self.write("u-feature-msg", "#7 ok\n")
        self.assertEqual(self.run_cmd(hook, msg, cwd=p).returncode, 0)

    def test_E12_C3_an_empty_receipt_never_matches_an_unwritable_tree(self):
        p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD="true")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        blob = self.git("hash-object", "-w", "--stdin", cwd=p) if False else self.run_cmd("git", "hash-object", "-w", "--stdin", cwd=p, stdin="x\n").stdout.strip()
        self.run_cmd("git", "update-index", "--index-info", cwd=p, check=True, stdin="100644 %s 1\tconflict.py\n100644 %s 2\tconflict.py\n" % (blob, blob))
        self.assertEqual(self.run_cmd("git", "write-tree", cwd=p).returncode != 0, True)
        open(os.path.join(p, ".git", "devflow-quick-receipt"), "w").close()
        r = self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p)
        self.assertEqual(r.returncode, 1, r.stdout)

    def test_E12_C4_the_staged_scan_wins_over_the_history_scan(self):
        p = self.project("p")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        for conf, rc in ((dict(SECRETS_CMD="false", SECRETS_STAGED_CMD="true"), 0),
                         (dict(SECRETS_CMD="true", SECRETS_STAGED_CMD="false"), 1),
                         (dict(SECRETS_CMD="false"), 1)):
            with self.subTest(conf):
                self.set_conf("p", **conf)
                self.assertEqual(self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p).returncode, rc)
                self.git("checkout", "--", ".devflow/qa.conf", cwd=p)

    def test_E08_C9_hooks_protect_gh_pages_and_refuse_deletions(self):
        p = self.project("p")
        zero = "0" * 40
        for ref in ("refs/heads/main", "refs/heads/develop", "refs/heads/gh-pages"):
            for local in ("a" * 40, zero):  # an update and a deletion
                with self.subTest(ref=ref, deletion=local == zero):
                    r = self.run_cmd(".devflow/scripts/hooks/pre-push", "origin", "url", cwd=p,
                                     stdin="refs/heads/x %s %s %s\n" % (local, ref, "b" * 40))
                    self.assertEqual(r.returncode, 1)
        self.git("switch", "-q", "-C", "gh-pages", cwd=p)
        r = self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p)
        self.assertEqual(r.returncode, 1)
        self.assertIn("BLOCKED", r.stdout)

    def test_E02_C19_merge_commit_needs_no_issue_number(self):
        p = self.project("p")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        self.write("p/a.txt", "a\n")
        self.git("add", "a.txt", cwd=p)
        self.git("commit", "-q", "-m", "#7 a", cwd=p)
        self.git("switch", "-q", "main", cwd=p)
        self.write("p/b.txt", "b\n")
        self.git("add", "b.txt", cwd=p)
        self.git("commit", "-q", "-m", "b", cwd=p)
        self.git("switch", "-q", "feature/7/x", cwd=p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=p)
        r = self.run_cmd("git", "merge", "--no-edit", "main", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(len(self.git("log", "-1", "--format=%P", cwd=p).split()), 2)
        self.write("p/c.txt", "c\n")
        self.git("add", "c.txt", cwd=p)
        self.assertNotEqual(self.run_cmd("git", "commit", "-q", "-m", "no number", cwd=p).returncode, 0)


    def test_E06_C9_no_new_commit_on_develop_in_any_way(self):
        p = self.project("p", branch="develop")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        self.write("p/a.txt", "a\n")
        self.git("add", "a.txt", cwd=p)
        self.git("commit", "-q", "-m", "#7 a", cwd=p)
        self.git("switch", "-q", "develop", cwd=p)
        self.write("p/b.txt", "b\n")  # something to revert; reverting the first commit would remove the hooks themselves
        self.git("add", "b.txt", cwd=p)
        self.git("commit", "-q", "-m", "b", cwd=p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=p)
        head = self.git("rev-parse", "HEAD", cwd=p)
        for args, abort in ((("merge", "--no-ff", "--no-edit", "feature/7/x"), "merge"), (("revert", "--no-edit", "HEAD"), "revert"),
                            (("cherry-pick", "feature/7/x"), "cherry-pick")):
            with self.subTest(args[0]):
                r = self.run_cmd("git", *args, cwd=p)
                self.assertNotEqual(r.returncode, 0)
                self.assertIn("BLOCKED", r.stdout)
                self.assertEqual(self.git("rev-parse", "HEAD", cwd=p), head)
                self.run_cmd("git", abort, "--abort", cwd=p)
                self.git("reset", "-q", "--hard", cwd=p)
        self.git("switch", "-q", "feature/7/x", cwd=p)
        self.assertEqual(self.run_cmd("git", "revert", "--no-edit", "HEAD", cwd=p).returncode, 0)

    def test_E06_C9_first_commit_of_an_empty_repository_passes(self):
        p = self.project("p")
        self.git("checkout", "-q", "--orphan", "fresh", cwd=p)
        self.git("branch", "-D", "main", cwd=p)
        self.git("symbolic-ref", "HEAD", "refs/heads/main", cwd=p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=p)
        r = self.run_cmd("git", "commit", "-q", "-m", "first", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertNotEqual(self.run_cmd("git", "commit", "-q", "--allow-empty", "-m", "second", cwd=p).returncode, 0)

    def test_E06_C9_agents_name_their_model_on_release_branches(self):
        p = self.project("p")
        self.git("switch", "-q", "-c", "release/1.0.0", cwd=p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=p)
        self.assertEqual(self.run_cmd("git", "commit", "-q", "--allow-empty", "-m", "person", cwd=p).returncode, 0)
        self.env["CLAUDECODE"] = "1"
        r = self.run_cmd("git", "commit", "-q", "--allow-empty", "-m", "fix", cwd=p)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("AI-Model", r.stdout)
        self.assertEqual(self.run_cmd("git", "commit", "-q", "--allow-empty", "-m", "fix", "-m", "AI-Model: m", cwd=p).returncode, 0)

    def test_E06_C11_the_staged_secret_scan_has_its_own_command(self):
        p = self.project("p")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        for conf, rc in (({"SECRETS_CMD": "false"}, 1), ({"SECRETS_STAGED_CMD": "true"}, 0),
                         ({"SECRETS_CMD": "true", "SECRETS_STAGED_CMD": "false"}, 1)):
            with self.subTest(conf):
                self.set_conf("p", **conf)
                self.assertEqual(self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p).returncode, rc)
        self.assertIn("SECRETS_STAGED_CMD", repo_text(".devflow", "templates", "qa.conf"))
        self.assertIn("SECRETS_STAGED_CMD", repo_text(".devflow", "security", "security.md"))

    def test_E06_C11_documentation_with_a_non_ascii_name_needs_no_receipt(self):
        p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD="true")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        self.git("commit", "-qam", "conf", cwd=p)
        self.write("p/notlar-ç.md", "x\n")
        self.git("add", "-A", cwd=p)
        r = self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)


class QaTest(Base):
    def test_quick_layer_without_commands_is_not_green(self):
        r = self.run_cmd(".devflow/scripts/quick.sh", cwd=self.project("p"))
        self.assertNotEqual(r.returncode, 0)
        self.assertNotIn("GREEN", r.stdout)

    def test_full_qa_without_any_test_step_is_red(self):
        p = self.project("p")
        self.set_conf("p", STATIC_CMD="true")
        self.assertNotEqual(self.run_cmd(".devflow/scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("RESULT: RED", self.read("p/docs/logs/qa/manual.md"))

    def test_full_qa_with_a_passing_test_step_is_green(self):
        p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD="true")
        self.assertEqual(self.run_cmd(".devflow/scripts/quick.sh", cwd=p).returncode, 0)
        self.assertEqual(self.run_cmd(".devflow/scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("RESULT: GREEN", self.read("p/docs/logs/qa/manual.md"))


    def test_E02_C13_setup_runs_first_and_a_failing_setup_is_red(self):
        self.assertIn("SETUP_CMD", repo_text(".devflow", "templates", "qa.conf"))
        p = self.project("p")
        self.set_conf("p", SETUP_CMD="touch ran-setup", QUICK_TEST_CMD="test -f ran-setup")
        self.assertEqual(self.run_cmd(".devflow/scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("setup: PASS", self.read("p/docs/logs/qa/manual.md"))
        self.set_conf("p", SETUP_CMD="false", QUICK_TEST_CMD="true")
        self.assertNotEqual(self.run_cmd(".devflow/scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        report = self.read("p/docs/logs/qa/manual.md")
        self.assertIn("setup: FAIL", report)
        self.assertIn("RESULT: RED", report)


    def test_E02_C20_projects_side_by_side_can_freeze_the_same_epic(self):
        reports = []
        for name in ("one", "two"):
            p = self.project(name)
            self.set_conf(name, QUICK_TEST_CMD="true")
            self.git("add", "-A", cwd=p)
            self.git("commit", "-q", "-m", "conf", cwd=p)
            r = self.run_cmd(".devflow/scripts/full_qa.sh", "--freeze", "E01", cwd=p)
            self.assertEqual(r.returncode, 0, r.stdout)
            reports.append(os.path.join(p, "docs", "logs", "qa", "E01.md"))
        for report in reports:
            for _ in range(150):
                if os.path.exists(report) and "RESULT:" in read_file(report):
                    break
                time.sleep(0.2)
            else:
                self.fail("full QA did not finish: " + report)

    def test_E02_C20_failed_freeze_leaves_no_tag(self):
        p = self.project("p")
        os.makedirs(self.path(".qa-worktrees", "p-epic-E01-rc"))
        self.write(".qa-worktrees/p-epic-E01-rc/in-the-way", "x\n")
        self.assertNotEqual(self.run_cmd(".devflow/scripts/full_qa.sh", "--freeze", "E01", cwd=p).returncode, 0)
        self.assertEqual(self.git("tag", cwd=p), "")


class CleanupTest(Base):
    BRANCH = "feature/9/work"

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        self.git("branch", "develop", "main", cwd=self.p)
        self.git("init", "-q", "--bare", self.path("r.git"))
        self.git("remote", "add", "origin", self.path("r.git"), cwd=self.p)
        self.git("push", "-q", "origin", "main", cwd=self.p)
        self.git("checkout", "-q", "-b", self.BRANCH, cwd=self.p)
        self.write("p/w", "1")
        self.git("add", "w", cwd=self.p)
        self.git("commit", "-q", "-m", "work", cwd=self.p)
        self.git("push", "-q", "-u", "origin", self.BRANCH, cwd=self.p)
        self.pushed = self.git("rev-parse", "HEAD", cwd=self.p)
        self.git("branch", "-D", self.BRANCH, cwd=self.path("r.git"))
        self.env["PATH"] = self.path("bin") + os.pathsep + self.env["PATH"]
        self.fake_gh("")

    def fake_gh(self, merged_sha):
        os.chmod(self.write("bin/gh", "#!/bin/sh\necho '%s'\n" % merged_sha), 0o755)

    def cleanup(self, *args):
        self.git("checkout", "-q", "main", cwd=self.p)
        return self.run_cmd(".devflow/scripts/cleanup.sh", *args, cwd=self.p).stdout

    def branches(self):
        return self.git("branch", "--format=%(refname:short)", cwd=self.p).split()

    def test_branch_without_a_confirmed_merge_is_kept(self):
        self.assertIn("KEPT", self.cleanup())
        self.cleanup("--apply")
        self.assertIn(self.BRANCH, self.branches())

    def test_merged_branch_with_unpushed_work_is_kept(self):
        self.fake_gh(self.pushed)
        self.write("p/w", "2")
        self.git("commit", "-qam", "unpushed", cwd=self.p)
        self.cleanup()
        self.cleanup("--apply")
        self.assertIn(self.BRANCH, self.branches())

    def test_squash_merged_branch_is_listed_then_deleted(self):
        self.fake_gh(self.pushed)
        self.assertIn("branch: " + self.BRANCH, self.cleanup())
        self.assertIn(self.BRANCH, self.branches())
        self.cleanup("--apply")
        self.assertNotIn(self.BRANCH, self.branches())

    def test_apply_deletes_only_what_was_listed(self):
        self.fake_gh(self.pushed)
        self.assertIn("not listed", self.cleanup("--apply"))
        self.assertIn(self.BRANCH, self.branches())


    def test_E02_C12_branch_without_commits_of_its_own_is_kept(self):
        self.git("branch", "feature/3/old-idea", "develop", cwd=self.p)
        self.git("checkout", "-q", "develop", cwd=self.p)
        self.write("p/later", "1")
        self.git("add", "later", cwd=self.p)
        self.git("commit", "-q", "-m", "later", cwd=self.p)
        self.git("branch", "feature/2/new-idea", "develop", cwd=self.p)
        out = self.cleanup()
        for b in ("feature/2/new-idea", "feature/3/old-idea"):
            with self.subTest(b):
                self.assertNotIn("branch: " + b, out)
                self.assertRegex(out, r"KEPT.*" + b)
        self.cleanup("--apply")
        self.assertIn("feature/2/new-idea", self.branches())
        self.assertIn("feature/3/old-idea", self.branches())


    def test_E02_C21_feature_branches_are_never_checked_against_main(self):
        self.fake_gh(self.pushed)
        self.git("checkout", "-q", "main", cwd=self.p)
        self.git("merge", "-q", "--no-ff", "-m", "merge", self.BRANCH, cwd=self.p)  # in main, not in develop
        self.fake_gh("")
        self.assertNotIn("branch: " + self.BRANCH, self.cleanup())
        self.git("branch", "-D", "develop", cwd=self.p)
        self.fake_gh(self.pushed)
        out = self.cleanup()
        self.assertNotIn("branch: " + self.BRANCH, out)
        self.assertRegex(out, r"KEPT \(no develop branch.*" + self.BRANCH)
        self.cleanup("--apply")
        self.assertIn(self.BRANCH, self.branches())

    def test_E02_C21_release_and_hotfix_branches_are_checked_against_main(self):
        for b in ("release/1.0", "hotfix/4/fix-login", "release/2.0"):
            self.git("checkout", "-q", "-b", b, "main", cwd=self.p)
            self.write("p/" + b.replace("/", "-"), "1")
            self.git("add", "-A", cwd=self.p)
            self.git("commit", "-q", "-m", b, cwd=self.p)
            self.git("push", "-q", "-u", "origin", b, cwd=self.p)
        self.git("checkout", "-q", "main", cwd=self.p)
        for b in ("release/1.0", "hotfix/4/fix-login"):
            self.git("merge", "-q", "--no-ff", "-m", "merge " + b, b, cwd=self.p)
        out = self.cleanup()
        self.assertIn("branch: release/1.0", out)
        self.assertIn("branch: hotfix/4/fix-login", out)
        self.assertNotIn("branch: release/2.0", out)
        self.assertRegex(out, r"NOTE.*release/1\.0.*develop")
        self.cleanup("--apply")
        self.assertNotIn("release/1.0", self.branches())
        self.assertIn("release/2.0", self.branches())
        self.assertIn("main", self.branches())
        self.assertIn("develop", self.branches())


    def test_E06_C6_only_finished_qa_copies_are_removed(self):
        self.p = self.project("with space/p")
        for label in ("E01", "release-1.0.0"):
            copy = self.path("with space", ".qa-worktrees", "p-epic-%s-rc2" % label)
            report = "with space/p/docs/logs/qa/%s.md" % label
            self.git("worktree", "add", "-q", "--detach", copy, cwd=self.p)
            with self.subTest(label):
                self.assertRegex(self.cleanup(), r"SKIPPED.*" + re.escape(copy))
                self.cleanup("--apply")
                self.assertTrue(os.path.isdir(copy), "not started")
                self.write(report, "# Full QA\n")
                self.cleanup("--apply")
                self.assertTrue(os.path.isdir(copy), "still running")
                self.write(report, "# Full QA\nRESULT: GREEN\n")
                self.assertIn("worktree: " + copy, self.cleanup())
                self.cleanup("--apply")
                self.assertFalse(os.path.exists(copy))


class ReceiptTest(Base):
    """E01: a commit needs a quick.sh receipt for exactly the staged content (named test_E01_Cn_...)."""

    def setUp(self):
        super().setUp()
        self.marker = self.path("marker")
        self.p = self.ready("echo run >> %s" % self.marker)

    def ready(self, quick, name="p"):
        """A project on a feature branch whose configuration is committed and whose hooks are on."""
        p = self.project(name)
        self.git("switch", "-q", "-c", "feature/1/x", cwd=p)
        self.set_conf(name, QUICK_TEST_CMD=quick)
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "conf", cwd=p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=p)
        return p

    def stage(self, rel="a.py", text="x = 1\n", cwd=None):
        cwd = cwd or self.p
        with open(os.path.join(cwd, rel), "w", encoding="utf-8") as f:
            f.write(text)
        self.git("add", rel, cwd=cwd)

    def quick(self, cwd=None):
        return self.run_cmd(".devflow/scripts/quick.sh", cwd=cwd or self.p)

    def receipt(self, cwd=None):
        cwd = cwd or self.p
        path = os.path.join(cwd, self.git("rev-parse", "--git-path", "devflow-quick-receipt", cwd=cwd))
        if not os.path.exists(path):
            return None
        with open(path, encoding="utf-8") as f:
            return f.read().strip()

    def commit(self, cwd=None):
        return self.run_cmd("git", "commit", "-q", "-m", "#1 x", cwd=cwd or self.p)

    def runs(self):
        return open(self.marker).read().count("run") if os.path.exists(self.marker) else 0

    def test_E01_C1_green_run_saves_the_fingerprint_of_the_staged_content(self):
        self.stage()
        self.assertEqual(self.quick().returncode, 0)
        self.assertEqual(self.receipt(), self.git("write-tree", cwd=self.p))

    def test_E01_C2_red_or_unconfigured_run_saves_no_receipt(self):
        self.stage()
        self.quick()
        self.assertIsNotNone(self.receipt())
        self.set_conf("p", QUICK_TEST_CMD="false")
        self.git("add", "-A", cwd=self.p)
        self.assertNotEqual(self.quick().returncode, 0)
        self.assertIsNone(self.receipt(), "a red run must also remove an older receipt")
        self.set_conf("p", QUICK_TEST_CMD="")
        self.git("add", "-A", cwd=self.p)
        self.assertNotEqual(self.quick().returncode, 0)
        self.assertIsNone(self.receipt())

    def test_E01_C3_unstaged_or_untracked_files_prevent_the_receipt(self):
        self.stage()
        self.write("p/a.py", "x = 2\n")
        r = self.quick()
        self.assertEqual(r.returncode, 0)
        self.assertIsNone(self.receipt())
        self.assertIn("receipt", r.stdout)
        self.git("add", "a.py", cwd=self.p)
        self.write("p/new.txt", "untracked\n")
        r = self.quick()
        self.assertEqual(r.returncode, 0)
        self.assertIsNone(self.receipt())
        self.assertIn("receipt", r.stdout)

    def test_E01_C3_ignored_files_do_not_prevent_the_receipt(self):
        self.stage(".gitignore", "ignored.txt\n")
        self.write("p/ignored.txt", "noise\n")
        self.assertEqual(self.quick().returncode, 0)
        self.assertIsNotNone(self.receipt())

    def test_E01_C4_matching_receipt_lets_the_commit_through_without_running_tests(self):
        self.stage()
        self.quick()
        self.assertEqual(self.runs(), 1)
        r = self.commit()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(self.runs(), 1, "pre-commit must not run the tests itself")

    def test_E01_C5_missing_or_stale_receipt_blocks_the_commit(self):
        self.stage()
        r = self.commit()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn(".devflow/scripts/quick.sh", r.stdout)
        self.quick()
        self.stage("b.py", "y = 2\n")  # staged content changed after the run
        r = self.commit()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn(".devflow/scripts/quick.sh", r.stdout)

    def test_E01_C6_markdown_only_commit_needs_no_receipt(self):
        self.stage("NOTES.md", "notes\n")
        self.assertEqual(self.commit().returncode, 0)
        self.stage("NOTES.md", "more notes\n")
        self.stage()
        self.assertNotEqual(self.commit().returncode, 0, "a code file next to a .md file still needs a receipt")

    def test_E01_C7_unconfigured_project_is_not_locked_out(self):
        p = self.ready("", name="q")
        self.stage(cwd=p)
        r = self.commit(cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)

    def test_E01_C8_each_worktree_has_its_own_receipt(self):
        wt = self.path("wt")
        self.git("worktree", "add", "-q", "-b", "feature/1/y", wt, cwd=self.p)
        self.stage()
        self.stage(cwd=wt)
        self.assertEqual(self.git("write-tree", cwd=self.p), self.git("write-tree", cwd=wt))
        self.quick()
        self.assertNotEqual(self.commit(cwd=wt).returncode, 0)
        self.assertEqual(self.commit().returncode, 0)

    def test_E05_C5_kit_scripts_need_a_receipt(self):
        for rel in (".devflow/scripts/quick.sh", ".devflow/qa.conf"):
            with open(self.path("p", rel), "a", encoding="utf-8") as f:
                f.write("# changed\n")
            self.git("add", "-A", cwd=self.p)
            self.assertNotEqual(self.commit().returncode, 0, rel)
            self.git("reset", "-q", "--hard", cwd=self.p)

    def test_commits_during_a_rebase_need_no_receipt(self):
        self.stage()
        os.makedirs(os.path.join(self.p, self.git("rev-parse", "--git-path", "rebase-merge", cwd=self.p)))
        r = self.commit()
        self.assertEqual(r.returncode, 0, r.stdout)


    def test_E02_C10_plan_and_devflow_files_need_no_receipt(self):
        self.write("p/.devflow/manifest.tsv", "abc\tdocs/x.md\n")
        self.write("p/docs/plan/epics/E01-x/evidence.json", "{}\n")
        self.git("add", "-A", cwd=self.p)
        r = self.commit()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.write("p/docs/plan/epics/E01-x/evidence.json", "{\"a\": 1}\n")
        self.git("add", "-A", cwd=self.p)
        self.stage()
        self.assertNotEqual(self.commit().returncode, 0, "a code file next to them still needs a receipt")


class VerifyTest(Base):
    def task(self, issue):
        p = self.project("p")
        self.write("p/docs/plan/epics/E01-x/tasks/t1.md",
                   "---\nid: T1\nissue: %s\nstatus: in_progress\nbranch: feature/5/x   # feature/<no>/<text>\n"
                   "pr:   # none yet\n---\n- E01-C1: works\n" % issue)
        self.write("p/qa_tests/test_a.py", "def test_E01_C1_works(): pass\n")
        return p

    def audit(self, p):
        return self.run_cmd(sys.executable, ".devflow/scripts/verify.py", "audit", cwd=p).stdout

    def test_issue_number_may_start_with_a_hash(self):
        for value in ("5", "#5", "#5  # note"):
            with self.subTest(value):
                out = self.audit(self.task(value))
                self.assertNotIn("issue number missing", out)
                self.assertNotIn("differs from the issue field", out)
                shutil.rmtree(self.path("p"))

    def test_audit_uses_test_dirs_from_qa_conf(self):
        p = self.task("5")
        self.assertIn("no tagged test found", self.audit(p))
        self.set_conf("p", TEST_DIRS="qa_tests")
        self.assertNotIn("no tagged test found", self.audit(p))


    def test_E02_C6_audit_accepts_hotfix_branches_and_rejects_bad_names(self):
        for branch, flagged in (("hotfix/5/fix-login", False), ("feature/5/Bad_Name", True), ("release/1.0", True)):
            with self.subTest(branch):
                p = self.task("5")
                self.write("p/docs/plan/epics/E01-x/tasks/t1.md",
                           "---\nid: T1\nissue: 5\nstatus: in_progress\nbranch: %s\npr:\n---\n- E01-C1: works\n" % branch)
                self.assertEqual("branch name violates" in self.audit(p), flagged)
                shutil.rmtree(p)


    def test_E02_C6_audit_accepts_the_release_names_the_hooks_accept(self):
        p = self.task("5")
        self.git("switch", "-q", "-c", "release/1.0-rc1", cwd=p)
        self.assertEqual(self.run_cmd(".devflow/scripts/hooks/pre-commit", cwd=p).returncode, 0)
        self.assertNotIn("branch name violates", self.audit(p))


    def test_E06_C2_items_that_are_no_criteria_are_reported(self):
        p = self.project("p")
        items = ("- **E01-C2**: bold", "- E01-C3 (manual): brackets", "- E01-C4 no colon", "- no ID at all", "1. E01-C5: numbered")
        for status, level in (("created", "WARNING"), ("in_progress", "ERROR")):
            self.write("p/docs/plan/epics/E01-x/tasks/t1.md",
                       "---\nid: T1\nissue: 5\nstatus: %s\nbranch:\npr:\n---\n## Goal\n- free text\n## Acceptance criteria\n- E01-C1: works\n"
                       "  - a detail\n- [ ] E01-C6 [manual]: fine\n%s\n## Notes\n- free text\n" % (status, "\n".join(items)))
            lines = [l for l in self.audit(p).splitlines() if "not read as a criterion" in l]
            self.assertEqual(len(lines), len(items), lines)
            for item, line in zip(items, lines):
                self.assertTrue(line.startswith("- " + level), line)
                self.assertIn(item, line)

    def test_E06_C2_the_plans_of_the_kit_have_no_such_items(self):
        r = self.run_cmd(sys.executable, "-c", "import sys; sys.path.insert(0, %r); sys.dont_write_bytecode = True; import verify\n"
                         "print([g['unread'] for e in verify.list_epics(%r) for g in verify.read_tasks(%r, e) if g['unread']])"
                         % (os.path.join(REPO, ".devflow", "scripts"), REPO, REPO))
        self.assertEqual(r.stdout.strip(), "[]")


class DevflowTest(Base):
    def install(self, *args):
        self.env["CLAUDE_SKILLS_DIR"] = self.path("skills")
        self.run_cmd(INSTALLER, "-t", "claude", *args, check=True)
        self.kit = self.path("skills", "devflow", "kit")
        return self.path("skills", "devflow", "scripts", "devflow.sh")

    def init(self, script, name="p"):
        os.makedirs(self.path(name), exist_ok=True)
        return self.run_cmd(script, "init", "--project", self.path(name), check=True).stdout

    def update(self, script, *args):
        return self.run_cmd(script, "update", "--project", self.path("p"), *args, check=True).stdout

    def change_kit(self, rel):
        with open(os.path.join(self.kit, rel), "a", encoding="utf-8") as f:
            f.write("\nnew kit content\n")

    def test_linked_install_finds_the_kit(self):
        self.init(self.install("--link"))
        self.assertTrue(os.path.exists(self.path("p", "AGENTS.md")))

    def test_init_in_a_worktree_installs_the_hooks(self):
        main = self.project("main")
        self.git("worktree", "add", "-q", "-b", "feature/1/a", self.path("wt"), cwd=main)
        self.init(DEVFLOW, "wt")
        self.assertEqual(self.git("config", "core.hooksPath", cwd=self.path("wt")), ".devflow/scripts/hooks")

    def test_init_points_out_files_that_leave_the_rules_inactive(self):
        self.write("p/CLAUDE.md", "my rules\n")
        self.write("p/.claude/settings.json", "{}\n")
        out = self.init(DEVFLOW)
        self.assertRegex(out, r"ATTENTION.*CLAUDE\.md")
        self.assertRegex(out, r"ATTENTION.*settings\.json")
        self.assertEqual(self.read("p/CLAUDE.md"), "my rules\n")
        self.assertNotIn("ATTENTION", self.init(DEVFLOW, "clean"))

    def test_second_init_keeps_the_manifest_baseline(self):
        script = self.install()
        self.init(script)
        self.change_kit(".devflow/qa/bug-fixing.md")
        self.init(script)
        out = self.update(script)
        self.assertRegex(out, r"UPDATE +.devflow/qa/bug-fixing\.md")
        self.assertNotIn("CONFLICT", out)

    def test_update_adds_updates_and_reports_conflicts(self):
        script = self.install()
        self.init(script)
        self.change_kit(".devflow/qa/bug-fixing.md")
        self.change_kit(".devflow/qa/test-structure.md")
        self.write("p/.devflow/qa/test-structure.md", "mine\n")
        self.write("p/.devflow/qa.conf", "mine\n")
        self.update(script)
        self.assertNotIn("new kit content", self.read("p/.devflow/qa/bug-fixing.md"))
        self.update(script, "--apply")
        self.assertIn("new kit content", self.read("p/.devflow/qa/bug-fixing.md"))
        self.assertEqual(self.read("p/.devflow/qa/test-structure.md"), "mine\n")
        self.assertIn("new kit content", self.read("p/.devflow/qa/test-structure.md.new"))
        self.assertEqual(self.read("p/.devflow/qa.conf"), "mine\n")

    def test_E06_C12_an_older_kit_is_refused(self):
        script = self.install()
        self.init(script)
        for installed, refused in (("99.0.0", True), ("0.10.0", True), ("0.9.0", False), ("0.8.9", False), ("unknown", False)):
            with self.subTest(installed):
                with open(os.path.join(self.kit, "VERSION"), "w", encoding="utf-8") as f:
                    f.write("0.9.0\n")
                self.write("p/.devflow/version", installed + "\n")
                for args in (("update",), ("update", "--apply"), ("init",)):
                    r = self.run_cmd(script, args[0], "--project", self.path("p"), *args[1:])
                    self.assertEqual(r.returncode != 0, refused, r.stdout)
                    if refused:
                        self.assertIn("older than", r.stdout)
                    self.write("p/.devflow/version", installed + "\n")

    def test_update_removes_files_dropped_from_the_kit(self):
        script = self.install()
        self.init(script)
        for f in ("trial-results.md", "bug-fixing.md"):
            os.remove(os.path.join(self.kit, ".devflow", "qa", f))
        self.write("p/.devflow/qa/bug-fixing.md", "mine\n")
        self.assertRegex(self.update(script), r"REMOVE +.devflow/qa/trial-results\.md")
        self.assertTrue(os.path.exists(self.path("p/.devflow/qa/trial-results.md")))
        self.update(script, "--apply")
        self.assertFalse(os.path.exists(self.path("p/.devflow/qa/trial-results.md")))
        self.assertEqual(self.read("p/.devflow/qa/bug-fixing.md"), "mine\n")

    def test_E02_C5_update_refreshes_plan_templates_but_not_epics(self):
        script = self.install()
        self.init(script)
        self.write("p/docs/plan/epics/E09-mine/epic.md", "mine\n")
        self.change_kit(".devflow/templates/task.md")
        out = self.update(script)
        self.assertRegex(out, r"UPDATE +.devflow/templates/task\.md")
        self.assertNotIn("docs/plan/epics/E09", out)
        self.assertEqual(self.read("p/docs/plan/epics/E09-mine/epic.md"), "mine\n")

    def test_E02_C11_project_profile_is_a_project_owned_file(self):
        self.assertIn("Quick layer command", repo_text("docs", "project-profile.md"))
        self.assertNotIn("Quick layer command", repo_text("AGENTS.md"))
        self.assertIn("docs/project-profile.md", repo_text("AGENTS.md"))
        script = self.install()
        self.init(script)
        self.assertTrue(os.path.exists(self.path("p", "docs", "project-profile.md")))
        self.write("p/docs/project-profile.md", "Project: mine\n")
        self.change_kit("docs/project-profile.md")
        self.change_kit("AGENTS.md")
        out = self.update(script, "--apply")
        self.assertNotIn("project-profile", out)
        self.assertEqual(self.read("p/docs/project-profile.md"), "Project: mine\n")
        self.assertIn("new kit content", self.read("p/AGENTS.md"))

    def test_E06_C14_projects_get_the_empty_settings_not_those_of_the_kit(self):
        template = repo_text(".devflow", "templates", "qa.conf")
        self.assertRegex(template, r'(?m)^QUICK_TEST_CMD=""')
        for script, name in ((self.install(), "p"), (DEVFLOW, "q")):
            self.init(script, name)
            self.assertEqual(self.read(name + "/.devflow/qa.conf"), template)
            self.assertEqual(self.read(name + "/.devflow/templates/qa.conf"), template)
        os.remove(self.path("p/.devflow/qa.conf"))
        self.update(self.path("skills", "devflow", "scripts", "devflow.sh"), "--apply")
        self.assertEqual(self.read("p/.devflow/qa.conf"), template)

    def test_E02_C14_installer_and_devflow_ship_the_same_items(self):
        installer = re.search(r'^KIT_ITEMS="([^"]*)"', repo_text("docs", "install-skill.sh"), re.M).group(1).split()
        helper = re.search(r'^ITEMS="([^"]*)"', repo_text("docs", "skills", "devflow", "scripts", "devflow.sh"), re.M).group(1).split()
        self.assertEqual(set(installer) - {"VERSION"}, set(helper))

    def test_E02_C11_update_adds_missing_project_owned_files(self):
        script = self.install()
        self.init(script)
        for rel in ("docs/project-profile.md", ".devflow/qa.conf"):
            os.remove(self.path("p", rel))
        out = self.update(script)
        self.assertRegex(out, r"ADD +docs/project-profile\.md")
        self.assertRegex(out, r"ADD +\.devflow/qa\.conf")
        self.update(script, "--apply")
        self.assertTrue(os.path.exists(self.path("p", "docs", "project-profile.md")))
        self.assertTrue(os.path.exists(self.path("p", ".devflow", "qa.conf")))
        self.assertNotIn("ADD", self.update(script))

    def test_E02_C7_init_points_out_a_missing_develop_branch(self):
        p = self.project("p")
        self.assertRegex(self.init(DEVFLOW), r"ATTENTION.*develop")
        self.git("branch", "develop", cwd=p)
        self.assertNotRegex(self.init(DEVFLOW), r"ATTENTION.*develop")

    def old_place(self, rel, version):
        """Where kit 0.5.0 (everything under docs/) or 0.4.0 (scripts/, plan/ and logs/ in the root) had a file."""
        special = {".devflow/qa.conf": "docs/scripts/qa.conf",
                   ".devflow/workflow/decision-records.md": "docs/architecture/decision-records.md",
                   ".devflow/templates/adr.md": "docs/architecture/adr/0000-template.md",
                   ".devflow/templates/brainstorm.md": "docs/brainstorm/_template.md"}
        rel = special.get(rel) or rel.replace(".devflow/templates/", "docs/plan/_templates/").replace(".devflow/", "docs/")
        return re.sub(r"^docs/(scripts|plan|logs)/", r"\1/", rel) if version == "0.4.0" else rel

    def old_layout(self, version="0.4.0"):
        """A project as an older kit left it, with one permission granted and files of its own next to the kit's."""
        p = self.path("p")
        self.git("init", "-q", "-b", "develop", p)
        self.git("commit", "-q", "--allow-empty", "-m", "init", cwd=p)
        script = self.install()
        self.init(script)
        os.remove(self.path("p/.gitattributes"))
        root = "" if version == "0.4.0" else "docs/"
        old = lambda text: text.replace(".devflow/", "docs/").replace("docs/scripts/", root + "scripts/")
        entries = [line.split("\t")[1] for line in self.read("p/.devflow/manifest.tsv").splitlines()]
        lines = []
        for rel in entries + [".devflow/qa.conf", "docs/logs/.gitkeep", "docs/logs/qa/.gitkeep", "docs/plan/epics/.gitkeep"]:
            to = self.old_place(rel, version)
            text = old(self.read("p/" + rel))
            mode = os.stat(self.path("p", rel)).st_mode
            os.remove(self.path("p", rel))
            os.chmod(self.write("p/" + to, text), mode)
            if rel in entries:
                lines.append(hashlib.sha256(text.encode()).hexdigest() + "\t" + to)
        for d, _, _ in sorted(os.walk(p), reverse=True):
            if "/.git" not in d and not os.listdir(d):
                os.rmdir(d)
        self.write("p/.devflow/manifest.tsv", "\n".join(lines) + "\n")
        self.write("p/.claude/settings.json", self.read("p/.claude/settings.json").replace('      "Bash(gh pr merge:*)",\n', ""))
        self.write("p/%sscripts/qa.conf" % root, 'JUNIT_GLOB="%sscripts/junit/*.xml"\n' % root)
        self.write("p/%splan/epics/E01-x/epic.md" % root, "mine\n")
        self.write("p/%splan/STATUS.md" % root, "mine\n")
        for rel in ("scripts/deploy.sh", "docs/scripts/own.sh", "docs/workflow/own.md", "docs/architecture/adr/0001-db.md",
                    "docs/brainstorm/idea.md", root + "logs/app.log"):
            self.write("p/" + rel, "mine\n")
        self.write("p/docs/qa/test-structure.md", "my rules\n")  # a kit file the project changed
        self.write("p/Makefile", "qa:\n\t%sscripts/quick.sh\n" % root)
        self.git("config", "core.hooksPath", root + "scripts/hooks", cwd=p)
        return script

    def tree(self):
        return sorted(os.path.relpath(os.path.join(d, f), self.path("p")) for d, _, files in os.walk(self.path("p"))
                      for f in files if "/.git/" not in d + "/")

    def check_move(self, version):
        script = self.old_layout(version)
        root = "" if version == "0.4.0" else "docs/"
        before = {f: self.read("p/" + f) for f in self.tree()}
        self.assertRegex(self.run_cmd(script, "init", "--project", self.path("p")).stdout, "run update first")
        out = self.update(script)
        self.assertIn("MOVE      %sscripts/quick.sh -> .devflow/scripts/quick.sh" % root, out)
        self.assertIn("MOVE      docs/workflow/git-workflow.md -> .devflow/workflow/git-workflow.md", out)
        self.assertRegex(out, r"UPDATE +\.devflow/scripts/quick\.sh")
        self.assertRegex(out, r"CONFLICT +\.devflow/qa/test-structure\.md")
        self.assertNotRegex(out, r"(ADD|REMOVE|KEPT) ")
        self.assertEqual({f: self.read("p/" + f) for f in self.tree()}, before)

        out = self.update(script, "--apply")
        for rel in ("docs/plan/epics/E01-x/epic.md", "docs/plan/STATUS.md", "scripts/deploy.sh", "docs/scripts/own.sh",
                    "docs/workflow/own.md", "docs/architecture/adr/0001-db.md", "docs/brainstorm/idea.md", root + "logs/app.log"):
            self.assertEqual(self.read("p/" + rel), "mine\n", rel)
        self.assertEqual(self.read("p/.devflow/qa/test-structure.md"), "my rules\n")
        self.assertIn("scripts/junit", self.read("p/.devflow/qa.conf"))
        self.assertTrue(os.access(self.path("p/.devflow/scripts/quick.sh"), os.X_OK))
        own = {"docs/scripts/own.sh", "docs/workflow/own.md", "docs/architecture/adr/0001-db.md", "docs/brainstorm/idea.md",
               "docs/plan/epics/E01-x/epic.md", "docs/plan/STATUS.md", "docs/coding-standards.md", "docs/project-profile.md",
               "docs/logs/.gitkeep", "docs/logs/qa/.gitkeep", "docs/plan/epics/.gitkeep", "scripts/deploy.sh", root + "logs/app.log"}
        self.assertEqual({f for f in self.tree() if f.startswith(("scripts/", "plan/", "logs/", "docs/"))}, own)
        settings = self.read("p/.claude/settings.json")
        hook = '"/.devflow/scripts/hooks/'  # every guard call, as many as the kit has
        self.assertEqual(settings.count(hook), repo_text(".claude", "settings.json").count(hook))
        self.assertIn('"Bash(./.devflow/scripts/cleanup.sh --apply:*)"', settings)
        self.assertNotRegex(settings, r"docs/scripts|[ (]scripts/")
        self.assertNotIn("gh pr merge", settings)  # the grant survives
        self.assertEqual(self.git("config", "core.hooksPath", cwd=self.path("p")), ".devflow/scripts/hooks")
        self.assertRegex(out, r"ATTENTION: \.devflow/qa\.conf")
        self.assertRegex(out, r"ATTENTION: Makefile")
        self.assertEqual(len(re.findall("ATTENTION", out)), 2, out)
        self.assertEqual(self.read("p/.gitattributes"), ".devflow/** linguist-generated\n")
        self.assertNotRegex(self.update(script), r"MOVE|ADD|UPDATE|REMOVE|REWRITE|CONFLICT")

    def test_E05_C3_E04_C11_update_moves_the_root_layout(self):
        self.check_move("0.4.0")

    def test_E05_C3_update_moves_the_docs_layout(self):
        self.check_move("0.5.0")

    def test_E05_C3_existing_files_at_the_new_place_are_not_overwritten(self):
        script = self.old_layout()
        self.write("p/docs/plan/epics/E01-x/epic.md", "other\n")
        self.write("p/.devflow/qa.conf", "other\n")
        out = self.update(script, "--apply")
        self.assertRegex(out, r"KEPT +plan/epics/E01-x/epic\.md")
        self.assertRegex(out, r"KEPT +scripts/qa\.conf")
        self.assertEqual(self.read("p/docs/plan/epics/E01-x/epic.md"), "other\n")
        self.assertEqual(self.read("p/plan/epics/E01-x/epic.md"), "mine\n")
        self.assertEqual(self.read("p/.devflow/qa.conf"), "other\n")

    def test_E05_C6_gitattributes_gets_one_line_and_keeps_the_rest(self):
        self.write("p/.gitattributes", "*.png binary")
        self.init(DEVFLOW)
        self.init(DEVFLOW)
        self.assertEqual(self.read("p/.gitattributes"), "*.png binary\n.devflow/** linguist-generated\n")
        self.write("q/.gitattributes", ".devflow/** -diff\n")  # the project decided itself
        self.init(DEVFLOW, "q")
        self.assertEqual(self.read("q/.gitattributes"), ".devflow/** -diff\n")

    def test_E04_C12_no_kit_readme_in_projects(self):
        script = self.install()
        self.init(script)
        self.assertEqual([f for f in self.tree() if "readme" in f.lower()], [])
        self.write("p/README.md", "mine\n")
        self.assertNotIn("README", self.update(script, "--apply"))

    def test_E04_C13_E04_C14_brainstorm_and_coding_standards_belong_to_the_project(self):
        draft = os.path.join(REPO, "docs", "brainstorm", "zz-test-draft.md")
        self.addCleanup(lambda: os.path.exists(draft) and os.remove(draft))
        self.write(draft, "kit draft\n")
        for script, name in ((self.install(), "p"), (DEVFLOW, "q")):
            self.init(script, name)
            self.assertFalse(os.path.exists(self.path(name, "docs", "brainstorm")))
            self.assertTrue(os.path.exists(self.path(name, ".devflow", "templates", "brainstorm.md")))
        self.assertFalse(os.path.exists(os.path.join(self.kit, "docs", "brainstorm")))
        script = self.path("skills", "devflow", "scripts", "devflow.sh")
        self.write("p/docs/brainstorm/idea.md", "mine\n")
        self.write("p/docs/coding-standards.md", "mine\n")
        self.change_kit("docs/coding-standards.md")
        self.change_kit(".devflow/templates/brainstorm.md")
        out = self.update(script, "--apply")
        self.assertRegex(out, r"UPDATE +\.devflow/templates/brainstorm\.md")
        self.assertNotIn("coding-standards", out)
        for rel in ("brainstorm/idea.md", "coding-standards.md"):
            self.assertEqual(self.read("p/docs/" + rel), "mine\n")

    def test_E04_C13_E04_C14_are_documented(self):
        self.assertIn("docs/brainstorm/", repo_text("AGENTS.md"))
        self.assertIn(".devflow/templates/brainstorm.md", repo_text(".devflow", "workflow", "planning-and-tracking.md"))
        self.assertIn("docs/coding-standards.md", repo_text("AGENTS.md"))
        self.assertIn("### Filling `docs/coding-standards.md`", repo_text("docs", "skills", "devflow", "SKILL.md"))

    def test_E04_C15_standards_can_be_drafted_from_decisions(self):
        skill = repo_text("docs", "skills", "devflow", "SKILL.md")
        self.assertIn("draft from ADR", skill)
        self.assertIn("docs/architecture/adr/", repo_text("docs", "coding-standards.md"))
        self.assertIn("coding-standards.md", repo_text(".devflow", "workflow", "decision-records.md"))

    def test_E05_C1_E05_C2_E04_C10_kit_in_devflow_project_in_docs(self):
        script = self.install()
        self.init(script)
        self.init(DEVFLOW, "q")
        for name in ("p", "q"):  # from the installed bundle and from the checkout
            tops = sorted(os.listdir(self.path(name)))
            self.assertEqual(tops, [".claude", ".devflow", ".gitattributes", ".github", ".gitignore", "AGENTS.md", "CLAUDE.md", "docs"])
            docs = sorted(os.path.relpath(os.path.join(d, f), self.path(name, "docs"))
                          for d, _, files in os.walk(self.path(name, "docs")) for f in files)
            self.assertEqual(docs, ["coding-standards.md", "logs/.gitkeep", "logs/qa/.gitkeep", "plan/epics/.gitkeep", "project-profile.md"])
            self.assertEqual(sorted(os.listdir(self.path(name, ".devflow"))),
                             ["manifest.tsv", "qa", "qa.conf", "scripts", "security", "templates", "version", "workflow"])
        for d in ("scripts", "workflow", "qa", "security"):
            self.assertFalse(os.path.exists(os.path.join(REPO, "docs", d)), d)
        self.assertNotIn(".devflow", repo_text(".gitignore"))

    def test_installer_help_shows_only_the_help_text(self):
        self.assertNotIn("set -euo", self.run_cmd(INSTALLER, "-h").stdout)


class MigrateTest(Base):
    """E07: `devflow.sh migrate` surveys a project under way (T01) and adds the skeleton to it (T02)."""

    def fake_gh(self, prs="", issues="", fail=False):
        """A directory with a `gh` that answers like GitHub; put first on PATH."""
        d = self.path("fakebin")
        os.makedirs(d, exist_ok=True)
        body = "exit 1" if fail else 'case "$1" in pr) printf "%s" "$PRS" ;; issue) printf "%s" "$ISSUES" ;; esac'
        with open(os.path.join(d, "gh"), "w") as f:
            f.write("#!/bin/sh\nPRS='%s'\nISSUES='%s'\n%s\n" % (prs, issues, body))
        os.chmod(os.path.join(d, "gh"), 0o755)
        self.env["PATH"] = d + os.pathsep + self.env["PATH"]

    def without_gh(self):
        """A PATH with the tools the script needs and no gh."""
        d = self.path("nogh")
        os.makedirs(d, exist_ok=True)
        for tool in ("bash", "sh", "env", "git", "awk", "sed", "grep", "cut", "sort", "find", "cat", "tr", "mktemp",
                     "rm", "mkdir", "dirname", "basename", "readlink", "cp", "mv", "paste", "head", "tail", "wc",
                     "date", "shasum", "sha256sum", "uname", "ls", "touch", "rmdir", "uniq", "xargs", "chmod", "sleep"):
            found = shutil.which(tool)
            if found and not os.path.exists(os.path.join(d, tool)):
                os.symlink(found, os.path.join(d, tool))
        self.env["PATH"] = d

    def old_project(self):
        """A project under way: a plan, a commit, a badly named branch, a good one, no develop, a dirty tree."""
        p = self.project("old")
        self.write("old/README.md", "my app\n")
        self.write("old/PLAN.md", "# plan\n- login\n")
        self.write("old/TODO.md", "- fix things\n")
        self.write("old/docs/plan/old-roadmap.md", "later\n")
        self.write("old/AGENTS.md", "my own rules\n")
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "work", cwd=p)
        self.git("branch", "fix-login", cwd=p)
        self.git("branch", "feature/3/ok-name", cwd=p)
        self.write("old/notes.txt", "uncommitted\n")
        return p

    def migrate(self, name="old", *args):
        return self.run_cmd(DEVFLOW, "migrate", "--project", self.path(name), *args)

    def snapshot(self, name):
        found = {}
        for d, _, files in os.walk(self.path(name)):
            for f in files:
                full = os.path.join(d, f)
                rel = os.path.relpath(full, self.path(name))
                if rel == os.path.join(".git", "index"):
                    continue
                with open(full, "rb") as fh:
                    found[rel] = hashlib.sha256(fh.read()).hexdigest()
        return found

    def test_E07_C1_the_survey_changes_nothing(self):
        self.old_project()
        self.fake_gh(prs="fix-login\n", issues="1\n2\n")
        before = self.snapshot("old")
        r = self.migrate()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(self.snapshot("old"), before)
        self.assertEqual(self.run_cmd("git", "config", "core.hooksPath", cwd=self.path("old")).stdout.strip(), "")
        self.assertFalse(os.path.exists(self.path("old", ".devflow", "version")))
        self.assertRegex(r.stdout, r"(?i)nothing (was )?changed")

    def test_E07_C2_it_lists_existing_plan_files_and_what_init_would_leave_alone(self):
        self.old_project()
        self.write("old/docs/plan/STATUS.md", "kit file\n")
        self.write("old/docs/plan/epics/E01-x/epic.md", "---\nid: E01\n---\n")
        out = self.migrate().stdout
        for found in ("PLAN.md", "TODO.md", "docs/plan/old-roadmap.md"):
            self.assertRegex(out, r"(?m)^PLAN +" + re.escape(found) + r"\b", out)
        self.assertNotRegex(out, r"(?m)^PLAN +.*(STATUS\.md|epic\.md)")
        self.assertRegex(out, r"(?m)^SKIPPED +AGENTS\.md", out)
        self.assertNotRegex(out, r"(?m)^SKIPPED +CLAUDE\.md", out)

    def test_E07_C3_obstacles_come_first(self):
        self.old_project()
        self.fake_gh(prs="fix-login\n")
        out = self.migrate().stdout
        self.assertRegex(out, r"(?m)^OBSTACLE +branch fix-login .*open PR: yes", out)
        self.assertNotIn("feature/3/ok-name", out)
        self.assertRegex(out, r"(?m)^OBSTACLE +no develop branch", out)
        self.assertRegex(out, r"(?m)^OBSTACLE +uncommitted changes", out)
        self.assertLess(out.rindex("OBSTACLE"), out.index("PLAN "), out)
        self.assertLess(out.rindex("OBSTACLE"), out.index("SKIPPED "), out)

    def test_E07_C3_a_branch_without_a_pr_and_a_clean_project_with_develop(self):
        p = self.old_project()
        self.fake_gh(prs="")
        self.assertRegex(self.migrate().stdout, r"(?m)^OBSTACLE +branch fix-login .*open PR: no")
        self.git("branch", "-D", "fix-login", cwd=p)
        self.git("branch", "develop", cwd=p)
        os.remove(self.path("old", "notes.txt"))
        out = self.migrate().stdout
        self.assertNotIn("OBSTACLE", out)
        self.assertIn("No obstacles", out)

    def test_E07_C4_without_gh_it_says_what_it_could_not_check(self):
        self.old_project()
        self.without_gh()
        r = self.migrate()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertRegex(r.stdout, r"(?m)^UNCHECKED +open pull requests.*gh", r.stdout)
        self.assertRegex(r.stdout, r"(?m)^OBSTACLE +branch fix-login .*open PR: unknown", r.stdout)
        self.assertRegex(r.stdout, r"(?m)^PLAN +PLAN\.md", r.stdout)

    def test_E07_C4_a_failing_gh_is_reported_not_fatal(self):
        self.old_project()
        self.fake_gh(fail=True)
        r = self.migrate()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertRegex(r.stdout, r"(?m)^UNCHECKED +open pull requests", r.stdout)

    def test_E07_C4_a_folder_that_is_not_a_repository_still_gets_a_survey(self):
        self.write("plain/TODO.md", "- a\n")
        self.without_gh()
        r = self.migrate("plain")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertRegex(r.stdout, r"(?m)^UNCHECKED +.*not a git repository", r.stdout)
        self.assertRegex(r.stdout, r"(?m)^PLAN +TODO\.md", r.stdout)

    def test_E07_C5_init_with_an_existing_plan_changes_nothing_and_points_to_migrate(self):
        self.old_project()
        before = self.snapshot("old")
        r = self.run_cmd(DEVFLOW, "init", "--project", self.path("old"))
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertRegex(r.stdout, r"/devflow migrate|devflow\.sh migrate")
        self.assertEqual(self.snapshot("old"), before)

    def test_E07_C5_init_of_a_project_without_a_plan_and_a_second_init_still_work(self):
        self.write("fresh/README.md", "new\n")
        self.run_cmd(DEVFLOW, "init", "--project", self.path("fresh"), check=True)
        self.write("fresh/PLAN.md", "added later\n")
        r = self.run_cmd(DEVFLOW, "init", "--project", self.path("fresh"))
        self.assertEqual(r.returncode, 0, r.stdout)  # already initialised: only missing files are added


    def test_E10_C1_without_a_scope_migrate_is_the_same_as_scope_all(self):
        self.old_project()
        self.fake_gh(prs="")
        plain = self.migrate()
        full = self.migrate("old", "--scope", "all")
        self.assertEqual(full.returncode, 0, full.stdout)
        self.assertEqual(full.stdout, plain.stdout)

    def test_E10_C2_scope_kit_writes_only_the_kit_files(self):
        self.old_project()
        self.fake_gh(prs="")
        before = self.snapshot("old")
        r = self.migrate("old", "--scope", "kit", "--apply")
        self.assertEqual(r.returncode, 0, r.stdout)
        after = self.snapshot("old")
        for rel in after:
            if rel not in before:
                self.assertTrue(rel.startswith((".devflow/", ".git/")) or rel == ".claude/settings.json", rel)
        for rel, digest in before.items():
            if not rel.startswith(".git/"):
                self.assertEqual(after.get(rel), digest, rel)
        self.assertTrue(os.path.exists(self.path("old", ".devflow", "version")))
        self.assertTrue(os.path.exists(self.path("old", ".claude", "settings.json")))
        for absent in ("CLAUDE.md", ".github", "docs/coding-standards.md", "docs/project-profile.md", ".gitignore"):
            self.assertFalse(os.path.exists(self.path("old", absent)), absent)

    def test_E10_C3_scope_kit_does_not_look_at_the_plan_or_the_issues(self):
        self.old_project()
        self.fake_gh(prs="", issues="1\n2\n")
        out = self.migrate("old", "--scope", "kit").stdout
        self.assertNotRegex(out, r"(?m)^PLAN ")
        self.assertNotIn("plan files", out.lower().replace("your plan files were not touched", ""))
        self.assertNotRegex(out, r"(?m)^(PLAN|ISSUE) ")
        done = self.migrate("old", "--scope", "kit", "--apply").stdout
        self.assertNotIn("convert them", done)

    def test_E10_C4_an_invalid_scope_stops_and_writes_nothing(self):
        self.old_project()
        self.fake_gh(prs="")
        before = self.snapshot("old")
        for args in (("--scope", "bogus"), ("--scope", "bogus", "--apply"), ("--scope",), ("--scope", "")):
            with self.subTest(msg=" ".join(args)):
                r = self.migrate("old", *args)
                self.assertNotEqual(r.returncode, 0, r.stdout)
                self.assertRegex(r.stdout, r"(?i)scope")
                self.assertEqual(self.snapshot("old"), before)

    def test_E10_C5_the_dry_run_lists_what_the_scope_would_write(self):
        self.old_project()
        self.fake_gh(prs="")
        before = self.snapshot("old")
        kit = self.migrate("old", "--scope", "kit").stdout
        full = self.migrate("old", "--scope", "all").stdout
        self.assertEqual(self.snapshot("old"), before)
        self.assertRegex(kit, r"(?m)^(ADD|SKIPPED) +\.devflow/scripts/")
        self.assertRegex(kit, r"(?m)^ADD +\.claude/settings\.json")
        for f in ("CLAUDE.md", "docs/coding-standards.md", ".gitignore"):
            self.assertNotRegex(kit, r"(?m)^ADD +%s" % re.escape(f))
            self.assertRegex(full, r"(?m)^ADD +%s" % re.escape(f))

    def test_E10_C6_the_skill_and_the_readme_describe_the_scope(self):
        skill = repo_text("docs", "skills", "devflow", "SKILL.md")
        self.assertIn("--scope", skill.split("## `/devflow migrate`", 1)[1].split("\n## ", 1)[0])
        self.assertIn("--scope kit", repo_text("README.md"))

    def apply(self, name="old"):
        return self.migrate(name, "--apply")

    def test_E07_C6_apply_adds_the_skeleton_and_overwrites_nothing(self):
        self.old_project()
        self.fake_gh(prs="")
        mine = {f: self.read("old/" + f) for f in ("AGENTS.md", "PLAN.md", "TODO.md", "README.md", "docs/plan/old-roadmap.md")}
        r = self.apply()
        self.assertEqual(r.returncode, 0, r.stdout)
        for f, text in mine.items():
            self.assertEqual(self.read("old/" + f), text, f)
        self.assertIn("@AGENTS.md", self.read("old/CLAUDE.md"))
        self.assertTrue(os.path.exists(self.path("old", ".devflow", "version")))
        self.assertTrue(os.path.exists(self.path("old", ".devflow", "manifest.tsv")))
        self.assertTrue(os.path.exists(self.path("old", ".devflow", "workflow", "git-workflow.md")))
        self.assertTrue(os.path.exists(self.path("old", "docs", "project-profile.md")))
        self.assertRegex(r.stdout, r"SKIPPED \(exists\): AGENTS\.md")
        self.assertRegex(r.stdout, r"(?m)^OBSTACLE", r.stdout)  # the survey comes first
        self.assertLess(r.stdout.index("OBSTACLE"), r.stdout.index("copied: CLAUDE.md"))
        self.assertNotIn("Survey only", r.stdout)
        update = self.run_cmd(DEVFLOW, "update", "--project", self.path("old"))
        self.assertEqual(update.returncode, 0, update.stdout)
        # the only difference left is the project's own AGENTS.md, which update asks to be merged by hand
        self.assertEqual(re.findall(r"CONFLICT +(\S+)", update.stdout), ["AGENTS.md"], update.stdout)

    def test_E07_C7_hooks_wait_while_a_branch_breaks_the_rule(self):
        p = self.old_project()
        self.fake_gh(prs="fix-login\n")
        r = self.apply()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(self.run_cmd("git", "config", "core.hooksPath", cwd=p).stdout.strip(), "")
        self.assertRegex(r.stdout, r"Hooks NOT installed.*fix-login", r.stdout)
        self.assertIn("install-hooks.sh", r.stdout)

    def test_E07_C7_hooks_are_installed_when_every_branch_follows_the_rule(self):
        p = self.old_project()
        self.git("branch", "-D", "fix-login", cwd=p)
        self.fake_gh(prs="")
        r = self.apply()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(self.git("config", "core.hooksPath", cwd=p), ".devflow/scripts/hooks")
        self.assertNotIn("Hooks NOT installed", r.stdout)

    def test_E07_C8_a_missing_develop_is_reported_and_not_created(self):
        p = self.old_project()
        self.fake_gh(prs="")
        r = self.apply()
        self.assertRegex(r.stdout, r"ATTENTION: no develop branch", r.stdout)
        self.assertEqual(self.git("branch", "--list", "develop", cwd=p), "")
        self.assertEqual(self.git("branch", "--list", "main", cwd=p).strip("* "), "main")

    def test_E07_C9_a_second_run_changes_nothing(self):
        self.old_project()
        self.fake_gh(prs="")
        self.assertEqual(self.apply().returncode, 0)
        before = self.snapshot("old")
        for args in ((), ("--apply",)):
            r = self.migrate("old", *args)
            self.assertNotEqual(r.returncode, 0, r.stdout)
            self.assertEqual(self.snapshot("old"), before)

    def test_E07_C10_a_project_with_the_kit_is_sent_to_update(self):
        self.write("kit/README.md", "had the kit before\n")
        self.run_cmd(DEVFLOW, "init", "--project", self.path("kit"), check=True)
        before = self.snapshot("kit")
        for args in ((), ("--apply",)):
            r = self.migrate("kit", *args)
            self.assertNotEqual(r.returncode, 0, r.stdout)
            self.assertRegex(r.stdout, r"update", r.stdout)
            self.assertEqual(self.snapshot("kit"), before)

    # --- E11: migrate merges an existing .claude/settings.json ---

    def own_settings(self, text=None):
        own = {
            "env": {"MY_FLAG": "1"},
            "permissions": {"allow": ["Bash(ls:*)"], "ask": ["Bash(rm:*)", "Bash(git tag:*)"], "deny": ["Bash(curl:*)"]},
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "echo mine"}]}]},
        }
        self.write("old/.claude/settings.json", text if text is not None else json.dumps(own, indent=2) + "\n")
        self.git("add", "-A", cwd=self.path("old"))
        self.git("commit", "-q", "-m", "settings", cwd=self.path("old"))
        return own

    def kit_settings(self):
        return kit_settings_json()

    def commands(self, settings):
        return [h["command"] for ev in settings.get("hooks", {}).values() for g in ev for h in g["hooks"]]

    def test_E11_C1_C2_apply_merges_without_loss_or_duplicates(self):
        self.old_project()
        own = self.own_settings()
        self.fake_gh(prs="")
        r = self.migrate("old", "--apply")
        self.assertEqual(r.returncode, 0, r.stdout)
        got = json.loads(self.read("old/.claude/settings.json"))
        kit = self.kit_settings()
        ask = got["permissions"]["ask"]
        for rule in kit["permissions"]["ask"]:
            self.assertEqual(ask.count(rule), 1, rule)
        for rule in own["permissions"]["ask"]:
            self.assertEqual(ask.count(rule), 1, rule)
        self.assertEqual(got["permissions"]["allow"], ["Bash(ls:*)"])
        self.assertEqual(got["permissions"]["deny"], ["Bash(curl:*)"] + [x for x in kit["permissions"].get("deny", []) if x != "Bash(curl:*)"])
        self.assertEqual(got["env"], {"MY_FLAG": "1"})
        cmds = self.commands(got)
        self.assertIn("echo mine", cmds)
        for c in self.commands(kit):
            self.assertEqual(cmds.count(c), 1, c)

    def test_E11_C3_invalid_json_stops_and_writes_nothing(self):
        self.old_project()
        self.own_settings("{ not json\n")
        self.fake_gh(prs="")
        before = self.snapshot("old")
        for args in (("--apply",), ()):
            with self.subTest(msg=" ".join(args)):
                r = self.migrate("old", *args)
                self.assertNotEqual(r.returncode, 0, r.stdout)
                self.assertRegex(r.stdout, r"settings\.json")
                self.assertEqual(self.snapshot("old"), before)

    def test_E11_C4_dry_run_lists_additions_and_apply_writes_them(self):
        self.old_project()
        self.own_settings()
        self.fake_gh(prs="")
        before = self.snapshot("old")
        out = self.migrate("old").stdout
        self.assertEqual(self.snapshot("old"), before)
        self.assertRegex(out, r"(?m)^MERGE +\.claude/settings\.json")
        self.assertIn("Bash(gh release:*)", out)  # a rule that is never grantable
        self.assertNotRegex(out, r"(?m)^ADD .*Bash\(git tag")  # a rule the project has is not an addition
        self.assertNotRegex(out, r"(?m)^SKIPPED +\.claude/settings\.json")

    def test_E11_C6_skill_and_readme_describe_the_merge(self):
        for rel, pattern in (("docs/skills/devflow/SKILL.md", r"(?s)settings\.json` is kept.{0,400}`MERGE`"), ("README.md", r"existing settings\.json is merged")):
            with open(os.path.join(REPO, rel), encoding="utf-8") as f:
                self.assertRegex(f.read(), pattern, rel)

    def test_E11_C5_both_scopes_merge_the_same_and_no_manual_merge_line(self):
        results = {}
        for scope in ("all", "kit"):
            with self.subTest(scope=scope):
                shutil.rmtree(self.path("old"), ignore_errors=True)
                self.old_project()
                self.own_settings()
                self.fake_gh(prs="")
                r = self.migrate("old", "--scope", scope, "--apply")
                self.assertEqual(r.returncode, 0, r.stdout)
                self.assertNotIn("merge $KIT", r.stdout)
                self.assertNotRegex(r.stdout, r"settings\.json does not run")
                self.assertNotIn("merge " + REPO, r.stdout)
                results[scope] = json.loads(self.read("old/.claude/settings.json"))
        self.assertEqual(results["all"], results["kit"])

class MigrateSkillTest(Base):
    """E07 T03: the skill tells the assistant how to convert an existing plan, and when to ask."""

    def section(self):
        skill = repo_text("docs", "skills", "devflow", "SKILL.md")
        self.assertIn("## `/devflow migrate`", skill)
        return " ".join(skill.split("## `/devflow migrate`", 1)[1].split("\n## ", 1)[0].split())

    def test_E07_C11_the_assistant_proposes_in_a_table_and_writes_only_after_approval(self):
        text = self.section()
        self.assertIn("scripts/devflow.sh migrate --project", text)
        for column in ("Old entry", "State", "New place", "Issue number"):
            self.assertIn(column, text)
        self.assertIn("one round", text)
        self.assertRegex(text, r"Write nothing until the user approves")

    def test_E07_C12_finished_work_is_a_record_not_an_epic(self):
        text = self.section()
        self.assertRegex(text, r"(?i)finished work[^.]*not an epic")
        self.assertRegex(text, r"(?i)record")
        self.assertIn("docs/history.md", text)

    def test_E07_C13_work_in_progress_keeps_its_issues_and_gets_criteria_ids(self):
        text = self.section()
        self.assertRegex(text, r"(?i)in progress[^.]*epic")
        self.assertIn("existing issue numbers", text)
        self.assertIn("in the test's name", text)
        self.assertRegex(text, r"(?i)without evidence")
        self.assertRegex(text, r"(?i)never GREEN|never write .*GREEN")

    def test_E07_C14_work_not_started_and_ideas(self):
        text = self.section()
        self.assertIn("not started", text)
        self.assertIn("when its turn comes", text)
        self.assertIn("docs/brainstorm/", text)

    def test_E07_C15_old_plan_files_are_never_touched_without_approval(self):
        text = self.section()
        self.assertRegex(text, r"(?i)never delete or overwrite[^.]*without (the user's )?approval")
        self.assertIn("now under `docs/plan/`", text)

    def test_E07_C16_branches_with_a_wrong_name(self):
        text = self.section()
        self.assertRegex(text, r"(?i)no open PR[^.]*renam")
        self.assertRegex(text, r"(?i)open PR[^.]*merge or close")
        self.assertIn("install-hooks.sh", text)
        self.assertIn("develop", text)

    def test_E07_C17_the_conversion_ends_with_the_audit(self):
        text = self.section()
        self.assertIn("verify.py audit --remote", text)
        self.assertRegex(text, r"(?i)what is left")

    def test_E07_C11_the_conversion_has_its_own_issue_and_branch(self):
        text = self.section()
        self.assertRegex(text, r"(?i)issue of its own|its own issue")
        self.assertIn("feature/<issue-no>/", text)


class MigrateDocsTest(Base):
    """E07 T04: the documentation names migrate; the installer ships no caches; the version moved."""

    def test_E07_C18_readme_in_both_languages_names_migrate(self):
        readme = repo_text("README.md")
        english, turkish = readme.split("## Türkçe", 1)
        for part in (english, turkish):
            self.assertIn("/devflow migrate", part)
        self.assertRegex(english, r"(?m)^/devflow migrate +#")
        self.assertRegex(english, r"(?i)under way|already running|existing project")
        self.assertIn("`/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`", english)
        self.assertIn("`/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`", turkish)

    def test_E07_C18_the_skill_names_migrate_in_its_description_and_in_init(self):
        skill = repo_text("docs", "skills", "devflow", "SKILL.md")
        description = skill.split("\n---", 1)[0]
        self.assertIn("`/devflow migrate`", description)
        init = skill.split("## `/devflow init`", 1)[1].split("\n## ", 1)[0]
        self.assertIn("/devflow migrate", init)
        self.assertRegex(" ".join(init.split()), r"(?i)plan[^.]*(stops|stop)[^.]*migrate|migrate[^.]*(already|existing) (has a )?plan")
        self.assertIn("/devflow migrate", repo_text("AGENTS.md"))

    def test_E07_C19_the_installer_ships_no_python_caches(self):
        made = []
        for rel in (".devflow/scripts/hooks", "docs/skills/devflow/scripts"):
            cache = os.path.join(REPO, rel, "__pycache__")
            if not os.path.isdir(cache):
                os.makedirs(cache)
                made.append(cache)
            with open(os.path.join(cache, "x.cpython-311.pyc"), "wb") as f:
                f.write(b"cache")
            made.append(os.path.join(cache, "x.cpython-311.pyc"))
        def clean():
            for item in reversed(made):
                if os.path.isfile(item):
                    os.remove(item)
                elif os.path.isdir(item) and not os.listdir(item):
                    os.rmdir(item)
        self.addCleanup(clean)
        self.env["CLAUDE_SKILLS_DIR"] = self.path("skills")
        self.run_cmd(INSTALLER, "-t", "claude", check=True)
        found = [d for d, _, files in os.walk(self.path("skills")) if "__pycache__" in d or any(f.endswith(".pyc") for f in files)]
        self.assertEqual(found, [])
        self.assertTrue(os.path.exists(self.path("skills", "devflow", "kit", ".devflow", "scripts", "hooks", "claude-guard.py")))

    def test_E07_C20_the_version_is_bumped_for_the_new_command(self):
        version = tuple(int(n) for n in repo_text("VERSION").strip().split("."))
        self.assertGreater(version, (0, 7, 0))
        self.assertGreaterEqual(version[:2], (0, 8))


class GrantsTest(Base):
    """.devflow/scripts/grants.py and the proof checks of the Claude guard."""

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        os.makedirs(self.path("p/.claude"))
        self.write("p/.claude/settings.json", committed_text(".claude/settings.json"))
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "settings", cwd=self.p)
        self.git("init", "-q", "--bare", self.path("r.git"))
        self.git("remote", "add", "origin", self.path("r.git"), cwd=self.p)
        self.git("checkout", "-q", "-b", "feature/7/x", cwd=self.p)
        self.git("push", "-q", "-u", "origin", "feature/7/x", cwd=self.p)
        self.head = self.git("rev-parse", "HEAD", cwd=self.p)
        self.env["PATH"] = self.path("bin") + os.pathsep + self.env["PATH"]
        self.gh({})

    def guard_path(self):
        """The guard of the test project: it reads the settings that sit next to it."""
        return self.path("p/.devflow/scripts/hooks/claude-guard.py")

    def settings(self):
        return json.loads(self.read("p/.claude/settings.json"))

    def grants(self, *args, tty=True):
        cmd = [sys.executable, ".devflow/scripts/grants.py", *args]
        if not tty:
            return self.run_cmd(*cmd, cwd=self.p, stdin="")
        master, slave = os.openpty()
        try:
            return subprocess.run(cmd, cwd=self.p, env=self.env, stdin=slave, text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        finally:
            os.close(master)
            os.close(slave)

    def gh(self, data):
        self.write("gh.json", json.dumps(data))
        os.chmod(self.write("bin/gh", "#!/bin/sh\ncat '%s'\n" % self.path("gh.json")), 0o755)

    def receipt(self):
        self.write("p/.git/devflow-quick-receipt", self.git("rev-parse", "HEAD^{tree}", cwd=self.p) + "\n")

    def guard(self, command):
        return self.run_cmd(sys.executable, self.guard_path(), stdin=json.dumps({"cwd": self.p, "tool_input": {"command": command}}))

    def assertAsks(self, command):
        r = self.guard(command)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn('"ask"', r.stdout, command)

    def assertSilent(self, command):
        r = self.guard(command)
        self.assertEqual((r.returncode, r.stdout), (0, ""), command)

    def test_E03_C1_nothing_is_granted_by_default(self):
        out = self.grants(tty=False).stdout
        for name in ("issue-open", "pr-open", "pr-merge", "issue-close", "cleanup"):
            self.assertRegex(out, r"(?m)^%s\s+not granted" % name)

    def test_E03_C2_grant_and_revoke_change_only_their_rules(self):
        before = self.settings()
        self.assertEqual(self.grants("grant", "pr-merge").returncode, 0)
        after = self.settings()
        self.assertEqual(set(before["permissions"]["ask"]) - set(after["permissions"]["ask"]), {"Bash(gh pr merge:*)"})
        self.assertEqual(before["hooks"], after["hooks"])
        self.assertRegex(self.grants().stdout, r"(?m)^pr-merge\s+granted")
        self.grants("grant", "all")
        self.assertNotRegex(self.grants().stdout, "not granted")
        self.assertNotIn("Bash(git push:*)", self.settings()["permissions"]["ask"])  # E08: push is a grant now
        self.assertIn("Bash(git tag:*)", self.settings()["permissions"]["ask"])  # tags and releases never are
        self.grants("revoke", "all")
        self.assertEqual(set(self.settings()["permissions"]["ask"]), set(before["permissions"]["ask"]))
        self.assertNotEqual(self.grants("grant", "git-push").returncode, 0)

    def test_E03_C3_the_agent_cannot_grant(self):
        for c in ("python3 .devflow/scripts/grants.py grant all", ".devflow/scripts/grants.py revoke cleanup",
                  "cd /x && ./.devflow/scripts/grants.py grant pr-merge", "bash -c 'python3 .devflow/scripts/grants.py grant all'"):
            self.assertEqual(self.guard(c).returncode, 2, c)
        self.assertSilent("python3 .devflow/scripts/grants.py")
        before = self.settings()
        self.assertNotEqual(self.grants("grant", "all", tty=False).returncode, 0)
        self.assertEqual(self.settings(), before)
        self.assertIn("Edit(/.claude/**)", before["permissions"]["ask"])

    def test_E03_C4_E03_C5_issue_needs_acceptance_criteria(self):
        self.write("p/good.md", "## Acceptance criteria\n- E01-C1: x\n")
        self.assertSilent("gh issue create --title t --body-file good.md")
        self.assertAsks("gh issue create --title t --body 'something'")
        self.assertAsks("gh issue create --title t --body-file missing.md")
        self.assertAsks("gh issue create -R other/repo --title t --body-file good.md")

    def test_E03_C4_E03_C5_pr_needs_base_clean_tree_push_and_receipt(self):
        c = "gh pr create --base develop --title t --body b"
        self.assertAsks(c)
        self.receipt()
        self.assertSilent(c)
        self.assertAsks("gh pr create --base main --title t")
        self.assertAsks("gh pr create --title t")
        self.write("p/new", "1")
        self.assertAsks(c)
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "#7 new", cwd=self.p)
        self.receipt()
        self.assertAsks(c)  # not pushed yet

    def test_E03_C4_E03_C5_merge_needs_develop_green_checks_and_receipt(self):
        pr = {"headRefOid": self.head, "baseRefName": "develop", "state": "OPEN", "statusCheckRollup": []}
        c = "gh pr merge 8 --squash"
        self.gh(pr)
        self.assertAsks(c)
        self.receipt()
        self.assertSilent(c)
        self.assertAsks("gh pr merge 8 --squash --admin")
        self.assertAsks("gh pr merge --squash 9")  # would check the PR of the current branch, not 9
        self.assertAsks("gh -R other/repo pr merge 8")
        for change in ({"baseRefName": "main"}, {"headRefOid": "0" * 40},
                       {"statusCheckRollup": [{"status": "COMPLETED", "conclusion": "FAILURE"}]},
                       {"statusCheckRollup": [{"status": "IN_PROGRESS", "conclusion": ""}]}):
            with self.subTest(change):
                self.gh(dict(pr, **change))
                self.assertAsks(c)
        self.gh(dict(pr, statusCheckRollup=[{"status": "COMPLETED", "conclusion": "SUCCESS"}, {"state": "SUCCESS"}]))
        self.assertSilent(c)

    def merge_ready(self, **change):
        self.receipt()
        pr = {"headRefOid": self.git("rev-parse", "HEAD", cwd=self.p), "baseRefName": "develop", "number": 8,
              "headRefName": "feature/7/x", "statusCheckRollup": [], "files": [{"path": "src/a"}], "changedFiles": 1,
              "commits": []}
        self.gh(dict(pr, **change))

    def test_E04_C3_merge_needs_the_plan_bookkeeping(self):
        task = "---\nid: T01\nissue: 7\nstatus: %s\npr: %s\n---\n"
        for status, pr, ok in (("in_progress", "", False), ("completed", "9", False), ("completed", "8", True)):
            with self.subTest(status=status, pr=pr):
                self.write("p/docs/plan/epics/E01-x/tasks/T01-x.md", task % (status, pr))
                self.git("add", "-A", cwd=self.p)
                self.git("commit", "-q", "-m", "#7 plan", cwd=self.p)
                self.merge_ready()
                (self.assertSilent if ok else self.assertAsks)("gh pr merge 8 --squash")

    def test_E04_C5_squash_must_keep_the_ai_model_lines(self):
        self.merge_ready(commits=[{"messageBody": "text\n\nAI-Model: claude-x"}, {"messageBody": "AI-Model: claude-y"}])
        self.assertAsks("gh pr merge 8 --squash")
        self.assertAsks("gh pr merge 8 --squash --body 'AI-Model: claude-x'")
        self.assertSilent("gh pr merge 8 --squash --body 'AI-Model: claude-x\nAI-Model: claude-y'")
        self.assertSilent("gh pr merge 8 --merge")

    def test_E05_C4_E04_C7_merge_hold_for_the_agents_own_rules(self):
        for path in ("AGENTS.md", "CLAUDE.md", ".devflow/workflow/git-workflow.md", ".devflow/qa/x.md", ".devflow/security/security.md",
                     ".devflow/scripts/hooks/pre-commit", ".devflow/scripts/verify.py", ".devflow/qa.conf", ".devflow/manifest.tsv", ".claude/settings.json", ".github/workflows/ci.yml"):
            with self.subTest(path):
                self.merge_ready(files=[{"path": path}])
                self.assertAsks("gh pr merge 8 --squash")
        self.merge_ready(files=[{"path": "src/a"}], changedFiles=150)  # gh lists only the first 100
        self.assertAsks("gh pr merge 8 --squash")
        self.merge_ready(files=[{"path": "scripts/deploy.sh"}, {"path": "docs/guide.md"}])
        self.assertSilent("gh pr merge 8 --squash")

    def test_E03_C4_E03_C5_issue_close_needs_a_merged_pr(self):
        self.gh([{"headRefName": "feature/7/x"}])
        self.assertSilent("gh issue close 7")
        self.assertAsks("gh issue close 70")
        self.gh([])
        self.assertAsks("gh issue close 7")

    def in_session(self, command, session):
        payload = {"cwd": self.p, "session_id": session, "tool_input": {"command": command}}
        return self.run_cmd(sys.executable, self.guard_path(), stdin=json.dumps(payload))

    def opened(self, session, command, output):
        """The PostToolUse hook sees the output of gh pr create or gh issue create."""
        payload = {"hook_event_name": "PostToolUse", "session_id": session, "cwd": self.p,
                   "tool_input": {"command": command}, "tool_response": {"stdout": output}}
        r = self.run_cmd(sys.executable, self.guard_path(), stdin=json.dumps(payload))
        self.assertEqual(r.returncode, 0, r.stdout)

    def assertAsksIn(self, command, session):
        r = self.in_session(command, session)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn('"ask"', r.stdout, "%s (session %s)" % (command, session))

    def assertSilentIn(self, command, session):
        r = self.in_session(command, session)
        self.assertEqual((r.returncode, r.stdout), (0, ""), "%s (session %s)" % (command, session))

    def test_E08_C1_E08_C2_the_new_grants_change_only_their_rules(self):
        expected = {"push": {"Bash(git push:*)"}, "pr-close": {"Bash(gh pr close:*)"},
                    "pr-edit": {"Bash(gh pr edit:*)", "Bash(gh pr comment:*)", "Bash(glab mr update:*)", "Bash(glab mr note:*)"},
                    "issue-edit": {"Bash(gh issue edit:*)", "Bash(gh issue comment:*)", "Bash(glab issue update:*)",
                                   "Bash(glab issue note:*)"}}
        self.assertNotRegex(self.grants(tty=False).stdout, r"(?m)^commit")  # no ask rule, so nothing to grant
        for name, rules in expected.items():
            with self.subTest(name):
                self.assertRegex(self.grants(tty=False).stdout, r"(?m)^%s\s+not granted" % name)
                before = set(self.settings()["permissions"]["ask"])
                self.assertEqual(self.grants("grant", name).returncode, 0)
                self.assertEqual(before - set(self.settings()["permissions"]["ask"]), rules)
                self.assertRegex(self.grants().stdout, r"(?m)^%s\s+granted" % name)
                self.grants("revoke", name)
                self.assertEqual(set(self.settings()["permissions"]["ask"]), before)

    def test_E08_C3_E08_C4_E08_C6_a_granted_push_covers_one_feature_branch_to_origin(self):
        one = ("git push -u origin feature/7/x", "git push origin HEAD", "git -c a=b push origin feature/7/x",
               "bash -c 'git push origin feature/7/x'", "git push origin")
        more = ("git push", "git push upstream feature/7/x", "git push origin feature/7/x feature/7/y", "git push --tags",
                "git push origin --tags", "git push origin --delete feature/7/x", "git push origin :feature/7/x",
                "git push origin foo", "git push --follow-tags origin feature/7/x", "git push origin refs/tags/v1")
        for c in one + more:
            with self.subTest(msg="not granted" + " " + c):
                self.assertAsks(c)
        self.grants("grant", "push")
        for c in one:
            with self.subTest(msg="granted" + " " + c):
                self.assertSilent(c)
        for c in more:
            with self.subTest(msg="still asked" + " " + c):
                self.assertAsks(c)
        for c in ("git push origin main", "git push -f origin feature/7/x", "git push origin HEAD:develop",
                  "git push origin HEAD:gh-pages"):
            with self.subTest(msg="blocked" + " " + c):
                self.assertEqual(self.guard(c).returncode, 2, c)

    def test_E08_C3_E08_C4_edits_need_something_this_session_opened(self):
        mine = ("gh pr edit 12 --title new", "gh pr edit 12 --body-file b.md", "gh pr comment 12 --body hi",
                "gh issue edit 40 --title t", "gh issue comment 40 --body hi", "git push origin HEAD && gh pr edit 12 --title t")
        other = ("gh pr edit 13 --title x", "gh pr edit 12 --base main", "gh pr edit 12 --add-label x", "gh pr edit --title x",
                 "gh issue edit 41 --title x", "gh -R o/r pr edit 12 --title x", "gh issue edit 40 --add-assignee me")
        self.opened("A", "gh pr create --base develop --title t --body b", "https://github.com/o/r/pull/12\n")
        self.opened("A", "gh issue create --title t --body-file b.md", "https://github.com/o/r/issues/40\n")
        for c in mine[:-1] + other:
            with self.subTest(msg="not granted" + " " + c):
                self.assertAsksIn(c, "A")
        self.grants("grant", "pr-edit", "issue-edit")
        for c in mine[:-1]:
            with self.subTest(msg="granted, opened here" + " " + c):
                self.assertSilentIn(c, "A")
                self.assertAsksIn(c, "B")  # another session opened nothing
        for c in other:
            with self.subTest(msg="granted, not covered" + " " + c):
                self.assertAsksIn(c, "A")

    def test_E08_C3_E08_C4_closing_needs_an_open_unmerged_pr_into_develop_that_this_session_opened(self):
        self.grants("grant", "pr-close")
        self.opened("A", "gh pr create --base develop --title t --body b", "https://github.com/o/r/pull/12\n")
        pr = {"state": "OPEN", "baseRefName": "develop", "mergedAt": None}
        self.gh(pr)
        self.assertSilentIn("gh pr close 12", "A")
        self.assertSilentIn("gh pr close 12 --comment superseded", "A")
        self.assertAsksIn("gh pr close 12", "B")
        self.assertAsksIn("gh pr close 13", "A")
        self.assertAsksIn("gh pr close 12 --delete-branch", "A")
        for change in ({"state": "MERGED"}, {"state": "CLOSED"}, {"baseRefName": "main"}, {"mergedAt": "2026-12-20T10:00:00Z"}):
            with self.subTest(change):
                self.gh(dict(pr, **change))
                self.assertAsksIn("gh pr close 12", "A")

    def test_E08_C5_settings_guard_and_docs_name_the_same_grants_and_protected_branches(self):
        spec = importlib.util.spec_from_file_location("grants_mod", os.path.join(REPO, ".devflow", "scripts", "grants.py"))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        ask = kit_settings_json()["permissions"]["ask"]
        docs = open(os.path.join(REPO, ".devflow", "workflow", "git-workflow.md"), encoding="utf-8").read()
        for name, (_, rules) in mod.GRANTS.items():
            with self.subTest(msg=name):
                for rule in rules:
                    self.assertIn(rule, ask, "a grant rule that settings.json does not ask for")
                self.assertIn("| `%s` |" % name, docs, "a grant that the proof table does not list")
        guard = open(GUARD, encoding="utf-8").read()
        protected = re.search(r"^PROTECTED = \(([^)]*)\)", guard, re.M).group(1)
        names = sorted(n.strip().strip('"') for n in protected.split(","))
        for hook in ("pre-commit", "pre-push", "prepare-commit-msg"):
            with self.subTest(msg=hook):
                text = open(os.path.join(REPO, ".devflow", "scripts", "hooks", hook), encoding="utf-8").read()
                found = re.search(r"(main[|a-z/.-]*gh-pages[|a-z/.-]*)\)", text)
                self.assertTrue(found, "no protected list in " + hook)
                self.assertEqual(sorted(n.replace("refs/heads/", "") for n in found.group(1).split("|")), names)

    def test_E08_C7_glab_steps_are_asked_with_every_grant_and_mr_close_has_an_ask_rule(self):
        self.assertIn("Bash(glab mr close:*)", self.settings()["permissions"]["ask"])
        self.grants("grant", "all")
        for c in ("glab mr close 5", "glab mr create --target-branch develop", "glab mr merge 3", "glab issue close 7",
                  "glab issue create --title t", "glab mr note 3 -m hi", "glab issue update 7 --title t",
                  "bash -c 'glab mr close 5'", "git push origin feature/7/x && glab mr close 5"):
            with self.subTest(msg=c):
                self.assertAsksIn(c, "A")

    def glab_session(self):
        self.opened("A", "glab mr create --target-branch develop --title t --description d", "https://gitlab.com/o/r/-/merge_requests/5\n")
        self.opened("A", "glab issue create --title t --description d", "https://gitlab.com/o/r/-/issues/7\n")

    def test_E13_C1_E13_C2_a_granted_glab_edit_is_silent_for_what_this_session_opened(self):
        self.glab_session()
        mine = ("glab mr note 5 -m hi", "glab mr update 5 --title new", "glab issue note 7 -m hi",
                "glab issue update 7 --description d")
        self.grants("grant", "pr-edit", "issue-edit")
        for c in mine:
            with self.subTest(msg="granted, opened here " + c):
                self.assertSilentIn(c, "A")
                self.assertAsksIn(c, "B")  # another session opened nothing

    def test_E13_C2_a_granted_glab_create_needs_its_proof(self):
        self.grants("grant", "issue-open", "pr-open")
        issue = "glab issue create --title t --description '## Acceptance criteria'"
        self.assertSilent(issue)
        self.assertAsks("glab issue create --title t --description 'something'")
        self.assertAsks("glab issue create --title t")
        self.assertAsks("glab issue create -R other/repo --title t --description 'acceptance criteria'")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "#7 grants", cwd=self.p)
        self.git("push", "-q", "origin", "feature/7/x", cwd=self.p)
        mr = "glab mr create --target-branch develop --title t --description d"
        self.assertAsks(mr)  # no receipt yet
        self.receipt()
        self.assertSilent(mr)
        self.assertSilent("glab mr create -b develop --title t")
        self.write("p/new", "1")
        self.assertAsks(mr)  # uncommitted changes

    def test_E13_C3_without_the_grant_or_the_proof_glab_is_asked(self):
        self.glab_session()
        for c in ("glab mr note 5 -m hi", "glab issue update 7 --title t"):
            self.assertAsksIn(c, "A")  # no grant
        self.grants("grant", "pr-edit", "issue-edit")
        for c in ("glab mr note 6 -m hi", "glab issue update 8 --title t", "glab mr update 5 --assignee me",
                  "glab -R o/r mr note 5 -m hi", "glab mr update 5 --target-branch main"):
            with self.subTest(msg=c):
                self.assertAsksIn(c, "A")
        self.grants("grant", "all")
        for c in ("glab mr merge 5", "glab mr close 5", "glab issue close 7", "glab release create v1"):
            with self.subTest(msg=c):
                self.assertAsksIn(c, "A")

    def test_E13_C4_glab_never_opens_the_protected_branches(self):
        self.grants("grant", "all")
        self.receipt()
        for c in ("glab mr create --target-branch main --title t", "glab mr create --target-branch gh-pages --title t",
                  "glab mr create --title t", "glab mr create -b develop --source-branch other --title t"):
            with self.subTest(msg=c):
                self.assertAsks(c)
        for branch in ("main", "develop", "gh-pages"):
            with self.subTest(msg=branch):
                self.assertEqual(self.guard("glab api -X DELETE projects/1/repository/branches/" + branch).returncode, 2)
        self.assertEqual(self.guard("glab api --method=DELETE projects/o%2Fr/repository/branches/main").returncode, 2)

    def test_E13_C5_settings_grants_and_docs_name_the_same_glab_rules(self):
        grants = repo_text(".devflow", "scripts", "grants.py")
        ask = self.settings()["permissions"]["ask"]
        docs = repo_text(".devflow", "workflow", "git-workflow.md")
        for rule in ("glab issue create", "glab mr create", "glab mr update", "glab mr note", "glab issue update", "glab issue note"):
            with self.subTest(msg=rule):
                self.assertIn("Bash(%s:*)" % rule, grants)
                self.assertIn("Bash(%s:*)" % rule, ask)
                self.assertIn(rule, docs)
        self.assertNotIn("always asked, with every grant", docs)

    def test_E08_C9_a_grant_never_opens_the_protected_branches(self):
        self.grants("grant", "all")
        for c in ("git push origin main", "git push origin --delete gh-pages", "git branch -D develop",
                  "git push -f origin feature/7/x"):
            with self.subTest(c):
                self.assertEqual(self.guard(c).returncode, 2, c)

    def test_E03_C6_cleanup_apply_is_in_the_ask_list(self):
        self.assertIn("Bash(.devflow/scripts/cleanup.sh --apply:*)", self.settings()["permissions"]["ask"])
        self.grants("grant", "cleanup")
        self.assertNotIn("cleanup.sh", self.read("p/.claude/settings.json"))

    def test_E06_C8_a_granted_cleanup_is_not_asked(self):
        command = json.dumps({"cwd": self.p, "tool_input": {"command": "bash %s/.devflow/scripts/cleanup.sh --apply" % self.p}})
        guard = os.path.join(self.p, ".devflow", "scripts", "hooks", "claude-guard.py")
        self.assertIn('"ask"', self.run_cmd(sys.executable, guard, stdin=command).stdout)
        self.grants("grant", "cleanup")
        self.assertEqual(self.run_cmd(sys.executable, guard, stdin=command).stdout, "")

    def test_E03_C7_permissions_are_documented(self):
        self.assertIn("## `/devflow permissions`", repo_text("docs", "skills", "devflow", "SKILL.md"))
        for parts in (("AGENTS.md",), (".devflow", "workflow", "git-workflow.md")):
            self.assertIn(".devflow/scripts/grants.py", repo_text(*parts))

    def test_E03_C8_e02_plan_matches_reality(self):
        task = repo_text("docs", "plan", "epics", "E02-review-fixes", "tasks", "T01-review-fixes.md")
        self.assertRegex(task, r"(?m)^status: completed$")
        self.assertRegex(task, r"(?m)^pr: 8$")

    def test_E04_C9_e03_plan_matches_reality(self):
        task = repo_text("docs", "plan", "epics", "E03-agent-permissions", "tasks", "T01-agent-permissions.md")
        self.assertRegex(task, r"(?m)^status: completed$")
        self.assertRegex(task, r"(?m)^pr: 10$")

    def test_E04_C8_rules_are_documented(self):
        self.assertRegex(repo_text(".devflow", "qa", "general-qa-standard.md"), r"(?i)never delete, skip or loosen")
        self.assertIn("3 fix rounds", repo_text(".devflow", "workflow", "git-workflow.md"))
        self.assertIn("--grep='^AI-Model", repo_text(".devflow", "workflow", "git-workflow.md"))


class AuditRemoteTest(Base):
    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        self.env["PATH"] = self.path("bin") + os.pathsep + self.env["PATH"]
        self.task()
        self.gh()

    def task(self, status="completed", pr="8"):
        self.write("p/docs/plan/epics/E01-x/epic.md", "---\nid: E01\nstatus: in_progress\nissue: 6\n---\n")
        self.write("p/docs/plan/epics/E01-x/tasks/T01-x.md", "---\nid: T01\nstatus: %s\nissue: 7\nbranch: feature/7/x\npr: %s\n---\n"
                   "- E01-C1: x\n" % (status, pr))

    def gh(self, pr=None, issue="CLOSED", extra=(), fail=False):
        base = {"number": 8, "state": "MERGED", "baseRefName": "develop", "headRefName": "feature/7/x"}
        base.update(pr or {})
        checks = base.pop("checks", [])
        self.write("pr-list", json.dumps([base, *extra]))
        self.write("issue-list", json.dumps([{"number": 7, "state": issue}, {"number": 6, "state": "OPEN"}]))
        self.write("pr-view", json.dumps({"statusCheckRollup": checks}))
        os.chmod(self.write("bin/gh", "#!/bin/sh\necho called >> '%s'\n%s\ncat \"%s/$1-$2\"\n" % (
            self.path("calls"), "exit 1" if fail else "", self.tmp)), 0o755)

    def audit(self, *args):
        return self.run_cmd(sys.executable, ".devflow/scripts/verify.py", "audit", *args, cwd=self.p)

    def remote(self):
        return self.audit("--remote").stdout

    def test_E04_C1_completed_task_must_be_merged_green_and_closed(self):
        self.assertNotIn("GitHub", self.remote())
        for kwargs, text in ((dict(pr={"state": "CLOSED"}), "not merged"), (dict(issue="OPEN"), "issue #7 is still open"),
                             (dict(pr={"headRefName": "feature/9/y"}), "belongs to branch"),
                             (dict(pr={"number": 5}), "PR #8 does not exist"),
                             (dict(pr={"checks": [{"conclusion": "FAILURE", "name": "ci"}]}), "not green")):
            with self.subTest(text):
                self.gh(**kwargs)
                self.assertRegex(self.remote(), r"ERROR .*GitHub: .*" + text)
        self.gh(pr={"state": "OPEN"}, issue="OPEN")  # bookkeeping is committed before the merge
        self.assertRegex(self.remote(), r"WARNING .*waiting for the merge")

    def test_E04_C1_network_only_when_asked_and_never_a_silent_pass(self):
        self.audit()
        self.assertFalse(os.path.exists(self.path("calls")))
        self.gh(fail=True)
        r = self.audit("--remote", "--strict")
        self.assertRegex(r.stdout, r"ERROR .*could not be read")
        self.assertEqual(r.returncode, 1)

    def test_E06_C17_branches_left_behind_after_the_merge_are_reported(self):
        self.assertNotIn("cleanup.sh", self.remote())
        self.git("branch", "feature/7/x", cwd=self.p)
        self.assertRegex(self.remote(), r"WARNING .*PR #8 is merged.*feature/7/x.*cleanup\.sh")
        self.gh(pr={"state": "OPEN"}, issue="OPEN")
        self.assertNotIn("cleanup.sh", self.remote())
        self.gh()
        self.git("branch", "-D", "feature/7/x", cwd=self.p)
        self.git("update-ref", "refs/remotes/origin/feature/7/x", "HEAD", cwd=self.p)
        self.assertRegex(self.remote(), r"WARNING .*PR #8 is merged.*origin/feature/7/x.*cleanup\.sh")

    def test_E04_C2_merged_pr_without_completed_task_is_reported(self):
        self.task(status="in_progress", pr="")
        self.assertRegex(self.remote(), r"ERROR .*T01-x.md.*GitHub: PR #8 is merged")
        self.task()
        self.gh(extra=[{"number": 9, "state": "MERGED", "baseRefName": "develop", "headRefName": "feature/20/z"},
                       {"number": 10, "state": "MERGED", "baseRefName": "develop", "headRefName": "feature/6/closing"}])
        out = self.remote()
        self.assertRegex(out, r"WARNING .*PR #9 .*no sub-task")
        self.assertNotIn("#10", out)


class AiTrailTest(Base):
    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        self.git("checkout", "-q", "-b", "feature/7/x", cwd=self.p)
        self.git("config", "core.hooksPath", ".devflow/scripts/hooks", cwd=self.p)

    def commit(self, name, text, *message):
        self.write("p/" + name, text)
        self.git("add", "-A", cwd=self.p)
        return self.run_cmd("git", "commit", "-q", *[x for m in message for x in ("-m", m)], cwd=self.p)

    def test_E04_C4_agent_commits_need_the_model_and_get_the_rest(self):
        self.env.update(CLAUDECODE="1", CLAUDE_EFFORT="medium", AI_AGENT="claude-code")
        r = self.commit("a", "1", "#7 a")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("AI-Model", r.stdout)
        self.assertEqual(self.commit("a", "1", "#7 a", "AI-Model: claude-x").returncode, 0)
        body = self.git("log", "-1", "--format=%(trailers)", cwd=self.p)
        self.assertEqual(body.split("\n"), ["AI-Model: claude-x", "AI-Thinking: medium", "AI-Agent: claude-code"])
        self.assertEqual(self.git("log", "-1", "--format=%an", cwd=self.p), "t")

    def test_E04_C4_people_are_not_affected(self):
        self.assertEqual(self.commit("a", "1", "#7 a").returncode, 0)
        self.assertEqual(self.git("log", "-1", "--format=%b", cwd=self.p), "")

    def test_E04_C6_private_data_is_blocked_without_printing_it(self):
        for secret in ("/Us" + "ers/alice/x", "/ho" + "me/alice/x", "C:\\Us" + "ers\\alice", "alice@gm" + "ail.com",
                       "-----BEGIN RSA PRIV" + "ATE KEY-----"):
            with self.subTest(secret):
                r = self.commit("note.md", "ok\nsee %s here\n" % secret, "#7 a")
                self.assertNotEqual(r.returncode, 0)
                self.assertIn("note.md:2", r.stdout)
                self.assertNotIn("alice", r.stdout)
        self.assertEqual(self.commit("note.md", "see /Us" + "ers/<name>/x\n", "#7 a").returncode, 0)

    def test_E04_C6_allowed_exceptions_and_removed_lines_pass(self):
        conf = self.read("p/.devflow/qa.conf")
        self.write("p/.devflow/qa.conf", conf + "PRIVACY_ALLOW='/ho" + "me/runner'\n")
        self.assertEqual(self.commit("a", "/ho" + "me/runner/x\n", "#7 a").returncode, 0)
        self.assertNotEqual(self.commit("b", "/ho" + "me/runner/x /ho" + "me/alice/x\n", "#7 b").returncode, 0)


class ReviewDocsTest(Base):
    """E02: directives, plan files and configuration agree with the scripts."""

    def test_E02_C1_docs_use_answers_that_approve_accepts(self):
        for path in markdown_files():
            for answer in re.findall(r"verify\.py approve \S+ (\S+)", read_file(path)):
                for word in answer.strip("`.,)").split("|"):
                    self.assertIn(word, ("yes", "no", "y", "n"), path)

    def test_E02_C2_e01_plan_matches_reality(self):
        task = repo_text("docs", "plan", "epics", "E01-test-receipt", "tasks", "T01-test-receipt.md")
        self.assertRegex(task, r"(?m)^status: completed$")
        self.assertRegex(task, r"(?m)^pr: #?\d+")
        p = self.path("p")
        for d in ("docs/plan", ".devflow", "docs/tests"):
            shutil.copytree(os.path.join(REPO, d), os.path.join(p, d), ignore=shutil.ignore_patterns("__pycache__"))
        r = self.run_cmd(sys.executable, ".devflow/scripts/verify.py", "audit", "--epic", "E01", "--strict", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertNotIn("ERROR", r.stdout)

    def test_E02_C3_version_is_bumped_and_the_rule_is_documented(self):
        version = repo_text("VERSION").strip()
        self.assertRegex(version, r"^\d+\.\d+\.\d+$")
        self.assertNotEqual(version, "0.2.0")
        self.assertRegex(repo_text("README.md"), r"`VERSION`")

    def test_E02_C4_no_directive_writes_notes_into_the_generated_file(self):
        for path in markdown_files():
            self.assertNotIn("recorded in the verification file", read_file(path), path)

    def test_E02_C5_update_is_described_correctly(self):
        for rel in (("README.md",), ("docs", "skills", "devflow", "SKILL.md")):
            text = repo_text(*rel)
            self.assertNotIn("`docs/plan/` or `docs/logs/`", text)
            self.assertNotIn("`.devflow/qa.conf`, `docs/plan/`, `docs/logs/`", text)
            self.assertIn("docs/plan/epics", text)

    def test_E02_C7_develop_is_required_everywhere(self):
        workflow = repo_text(".devflow", "workflow", "git-workflow.md")
        self.assertIn("`develop` is required", workflow)
        self.assertNotIn("otherwise `main`", workflow)
        self.assertNotIn("<integration-branch>", workflow)
        self.assertIn("develop...HEAD", repo_text(".github", "pull_request_template.md"))
        self.assertIn("default branch to `develop`", repo_text("docs", "skills", "devflow", "SKILL.md"))

    def test_E02_C11_the_profile_is_written_in_one_place(self):
        holders = [os.path.relpath(p, REPO) for p in markdown_files() if "Targeted test command:" in read_file(p)]
        self.assertEqual(holders, [os.path.join("docs", "project-profile.md")])

    def test_E02_C13_setup_command_is_documented(self):
        self.assertIn("SETUP_CMD", repo_text(".devflow", "qa", "epic-qa-gate.md"))
        self.assertIn("SETUP_CMD", repo_text("docs", "skills", "devflow", "SKILL.md"))
        self.assertIn("Setup command", repo_text("docs", "project-profile.md"))

    def test_E02_C8_squash_merge_and_branch_delete(self):
        text = repo_text(".devflow", "workflow", "git-workflow.md")
        self.assertIn("fails after a squash merge", text)
        self.assertNotIn("git branch -d feature/42/message-pagination", text)

    def test_E02_C9_agents_md_states_the_daily_order(self):
        rule = [l for l in repo_text("AGENTS.md").splitlines() if l.startswith("2. **On every change:**")][0]
        self.assertRegex(rule, r"git add.*.devflow/scripts/quick\.sh.*git commit")

    def test_E02_C15_gitignore_keeps_the_gradle_wrapper(self):
        p = self.path("p")
        os.makedirs(p)
        shutil.copy(os.path.join(REPO, ".gitignore"), p)
        self.git("init", "-q", ".", cwd=p)
        self.assertEqual(self.run_cmd("git", "check-ignore", "-q", "gradle/wrapper/gradle-wrapper.jar", cwd=p).returncode, 1)
        self.assertEqual(self.run_cmd("git", "check-ignore", "-q", "libs/app.jar", cwd=p).returncode, 0)

    def test_E02_C18_readme_says_how_the_kit_checks_itself(self):
        self.assertNotIn("does not run its own", repo_text("README.md"))
        self.assertIn("checks itself with its own gate", repo_text("README.md"))

    def test_E06_C15_the_kit_runs_its_own_gate(self):
        conf = repo_text(".devflow", "qa.conf")
        for key in ("STATIC_CMD", "UNUSED_CMD", "QUICK_TEST_CMD", "JUNIT_GLOB", "SECRETS_CMD", "SECRETS_STAGED_CMD"):
            self.assertRegex(conf, r"(?m)^%s=[\"'][^\"']" % key)
        keys = [set(re.findall(r"(?m)^([A-Z_]+)=", t)) for t in (conf, repo_text(".devflow", "templates", "qa.conf"))]
        self.assertEqual(*keys)

    def test_E06_C16_the_skill_fills_qa_conf_with_questions(self):
        skill = repo_text("docs", "skills", "devflow", "SKILL.md")
        section = skill.split("### Filling `.devflow/qa.conf`", 1)[1].split("\n### ", 1)[0]
        for text in ("Ask what the repository does not answer", "recommend", "one round", ".devflow/templates/qa.conf"):
            self.assertIn(text, section)
        self.assertIn("## `/devflow qa`", skill)
        self.assertIn("/devflow qa", repo_text("README.md").split("## Türkçe", 1)[1])

    def test_E17_C6_the_readme_is_a_product_summary_in_both_languages(self):
        english, turkish = repo_text("README.md").split("\n## Türkçe\n", 1)
        self.assertEqual(re.findall(r"(?m)^## (.+)$", english)[:6],
                         ["What it is", "Problems it solves", "How it works", "Getting started", "Commands", "Limits"])
        self.assertEqual(re.findall(r"(?m)^### (.+)$", turkish),
                         ["Nedir", "Hangi sorunları çözer", "Nasıl çalışır", "Başlangıç", "Komutlar", "Sınırlar"])

    def test_E17_C7_the_readme_describes_the_scope_of_the_quick_layer(self):
        readme = repo_text("README.md")
        self.assertNotIn("linters and all tests", readme)
        self.assertRegex(readme, r"quick\.sh +# .*what changed")

    def test_E06_C17_cleanup_is_the_last_step_of_every_merge(self):
        self.assertIn("cleanup.sh", repo_text(".devflow", "workflow", "session-handoff.md"))
        self.assertIn("A merge is not finished before the cleanup", repo_text("AGENTS.md"))


    def test_E06_C4_the_id_belongs_in_the_test_name(self):
        for path in markdown_files():
            self.assertNotIn("# proves:", read_file(path), path)
        self.assertIn("in the test's name", repo_text(".devflow", "workflow", "planning-and-tracking.md"))

    def test_E06_C13_documentation_matches_the_kit(self):
        readme = repo_text("README.md")
        self.assertNotIn("actually loading the skill have not been tried", readme)
        self.assertIn("`/devflow init`, `update`, `migrate`, `qa`, `gate`, `permissions`", readme)
        turkish = readme.split("## Türkçe", 1)[1]
        self.assertIn("AI-Model", turkish)
        self.assertIn("`permissions`", turkish)
        self.assertNotIn("have not yet been tried in a real repo", repo_text(".devflow", "workflow", "git-workflow.md"))
        workflow = repo_text(".devflow", "workflow", "git-workflow.md")
        self.assertIn("gh pr merge --merge", workflow)
        self.assertIn("first commit", workflow)
        self.assertIn("plan, git hooks) in `.devflow/` and `docs/`", repo_text("docs", "skills", "devflow", "SKILL.md"))
        self.assertNotIn(repo_text("VERSION").strip(), ("0.6.0",))


class EvidenceTest(Base):
    """E02-C17: full_qa.sh --freeze and the verify.py evidence, approve and close commands, end to end."""

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        self.write("p/docs/plan/epics/E01-x/epic.md", "---\nid: E01\ntitle: x\nstatus: in_progress\nissue: 3\n---\n")
        self.write("p/docs/plan/epics/E01-x/tasks/T01.md",
                   "---\nid: T01\nepic: E01\ntitle: x\nstatus: completed\nissue: 3\nbranch: feature/3/x\npr: 4\n---\n"
                   "- E01-C1: works\n- E01-C2 [manual]: reads well\n")
        self.write("p/tests/test_a.py", "def test_E01_C1_works(): pass\n")
        self.write("p/tests/make_junit.sh",
                   "mkdir -p docs/logs/junit\n"
                   "echo '<testsuite><testcase classname=\"t\" name=\"test_E01_C1_works\"/></testsuite>' > docs/logs/junit/r.xml\n")
        self.set_conf("p", QUICK_TEST_CMD="bash tests/make_junit.sh", JUNIT_GLOB="docs/logs/junit/*.xml", TEST_DIRS="tests")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "plan and tests", cwd=self.p)

    def freeze(self):
        r = self.run_cmd(".devflow/scripts/full_qa.sh", "--freeze", "E01", cwd=self.p)
        self.assertEqual(r.returncode, 0, r.stdout)
        report = self.path("p", "docs", "logs", "qa", "E01.md")
        for _ in range(150):
            if os.path.exists(report) and "RESULT:" in read_file(report):
                return read_file(report)
            time.sleep(0.2)
        self.fail("full QA did not finish:\n" + r.stdout)

    def verify(self, *args):
        return self.run_cmd(sys.executable, ".devflow/scripts/verify.py", *args, cwd=self.p, stdin="")

    def evidence(self):
        return json.loads(self.read("p/docs/plan/epics/E01-x/evidence.json"))["criteria"]

    def test_E02_C17_freeze_tags_runs_in_a_copy_and_links_the_evidence(self):
        report = self.freeze()
        self.assertIn("RESULT: GREEN", report)
        self.assertIn("evidence-linking: PASS", report)
        self.git("rev-parse", "--verify", "refs/tags/epic-E01-rc", cwd=self.p)
        crit = self.evidence()
        self.assertEqual(crit["E01-C1"]["result"], "GREEN")
        self.assertEqual(crit["E01-C2"]["result"], "EMPTY")
        self.assertTrue(os.path.exists(self.path("p/docs/plan/epics/E01-x/verification.md")))

    def test_E02_C17_approve_accepts_only_manual_criteria_and_real_answers(self):
        self.freeze()
        self.assertEqual(self.verify("approve", "E01-C1", "yes").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C9", "yes").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C2", "evet").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C2", "yes", "--note", "ok").returncode, 0)
        self.assertEqual(self.evidence()["E01-C2"]["result"], "GREEN")

    def test_E17_C5_an_id_in_the_output_of_a_test_is_no_evidence(self):
        self.write("p/r.xml", '<testsuite><testcase classname="t" name="test_other"><system-out>E01-C1</system-out></testcase></testsuite>')
        self.run_cmd(".devflow/scripts/verify.py", "evidence", "E01", "--tag", "t", "--commit", "HEAD", "--junit", "r.xml",
                     cwd=self.p, check=True)
        self.assertEqual(self.evidence()["E01-C1"]["result"], "EMPTY")

    def test_E05_C5_changed_kit_scripts_make_the_evidence_stale(self):
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        self.assertNotIn("code changed after tag", self.verify("close", "E01").stdout)
        self.git("add", "-A", cwd=self.p)
        self.write("p/.devflow/version", "9.9.9\n")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "close, kit state", cwd=self.p)
        self.assertNotIn("code changed after tag", self.verify("close", "E01").stdout)
        self.write("p/.devflow/scripts/quick.sh", "exit 0\n")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "kit script", cwd=self.p)
        self.assertIn("code changed after tag", self.verify("close", "E01").stdout)

    def test_E02_C17_close_needs_the_manual_answers_then_completes_the_epic(self):
        self.freeze()
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertIn("E01-C2", r.stdout)
        self.assertNotRegex(self.read("p/docs/plan/epics/E01-x/epic.md"), r"(?m)^status: completed")
        self.verify("approve", "E01-C2", "yes")
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("EPIC CLOSED", r.stdout)
        self.assertRegex(self.read("p/docs/plan/epics/E01-x/epic.md"), r"(?m)^status: completed")


    def land(self, rel, message):
        self.write("p/" + rel, message + "\n")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", message, cwd=self.p)

    def test_E06_C1_work_of_another_epic_does_not_block_closing(self):
        self.write("p/docs/plan/epics/E02-y/tasks/T01.md", "---\nid: T01\nstatus: completed\nissue: #8\npr: 9\n---\n- E02-C1: y\n")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "next plan", cwd=self.p)
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        self.land("y.py", "#8 the next epic (#9)")
        tip = self.git("rev-parse", "HEAD", cwd=self.p)
        for message in ("#3 late fix", "no number", "#8 and #3 together", "#77 unknown issue"):
            with self.subTest(message):
                self.land("x.py", message)
                r = self.verify("close", "E01")
                self.assertEqual(r.returncode, 1, r.stdout)
                self.assertIn("code changed after tag", r.stdout)
                self.git("reset", "-q", "--hard", tip, cwd=self.p)
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.land("z.py", "#3 hotfix long after")
        self.assertNotIn("code changed after tag", self.verify("audit").stdout)
        self.git("tag", "-d", "epic-E01-rc", cwd=self.p)
        self.assertNotIn("ERROR", self.verify("audit", "--epic", "E01").stdout)

    def test_E06_C1_a_tag_outside_the_history_blocks_closing(self):
        self.git("switch", "-q", "-c", "feature/3/x", cwd=self.p)
        self.land("x.py", "#3 x")
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        evidence = {n: self.read("p/docs/plan/epics/E01-x/" + n) for n in ("evidence.json", "verification.md")}
        self.git("stash", "-u", "-q", cwd=self.p)
        self.git("switch", "-q", "main", cwd=self.p)
        for n, text in evidence.items():
            self.write("p/docs/plan/epics/E01-x/" + n, text)
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("code changed after tag", r.stdout)

    def test_E06_C2_an_unread_criterion_blocks_closing(self):
        with open(self.path("p/docs/plan/epics/E01-x/tasks/T01.md"), "a", encoding="utf-8") as f:
            f.write("## Acceptance criteria\n- **E01-C3**: bold\n")
        self.git("commit", "-qam", "plan", cwd=self.p)
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("not read as a criterion", r.stdout)

    def again(self):
        os.remove(self.path("p/docs/logs/qa/E01.md"))
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "evidence", cwd=self.p)
        self.freeze()
        return self.evidence()["E01-C2"]["result"]

    def test_E06_C3_a_manual_answer_expires_when_the_code_or_the_text_changes(self):
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        self.assertEqual(self.again(), "GREEN")
        self.write("p/ui.py", "changed\n")
        self.assertEqual(self.again(), "EMPTY")
        self.verify("approve", "E01-C2", "yes")
        task = self.read("p/docs/plan/epics/E01-x/tasks/T01.md")
        self.write("p/docs/plan/epics/E01-x/tasks/T01.md", task.replace("reads well", "reads very well"))
        self.assertEqual(self.again(), "EMPTY")

    def test_E06_C4_an_id_only_in_a_comment_is_pointed_out(self):
        self.write("p/tests/test_a.py", "# E01-C1\ndef test_works(): pass\n")
        script = self.read("p/tests/make_junit.sh")
        self.write("p/tests/make_junit.sh", script.replace("test_E01_C1_works", "test_works"))
        self.git("commit", "-qam", "comment only", cwd=self.p)
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        self.assertRegex(self.verify("close", "E01").stdout, r"E01-C1: result EMPTY.*in the name of a test")

    def test_E06_C5_close_fills_an_empty_status(self):
        self.write("p/docs/plan/epics/E01-x/epic.md", "---\nid: E01\nstatus:\nissue: 3\n---\n")
        self.git("commit", "-qam", "plan", cwd=self.p)
        self.freeze()
        self.verify("approve", "E01-C2", "yes")
        self.assertEqual(self.verify("close", "E01").returncode, 0)
        self.assertEqual(self.read("p/docs/plan/epics/E01-x/epic.md"), "---\nid: E01\nstatus: completed\nissue: 3\n---\n")

class CommittedSettingsTest(Base):
    """E14-C3: the kit's tests see the committed settings.json, not the grants of whoever runs them."""

    def test_E14_C3_a_grant_in_the_working_tree_does_not_change_what_tests_read(self):
        p = self.project("g")
        self.write("g/.claude/settings.json", '{"permissions": {"ask": ["Bash(git push:*)"]}}\n')
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "settings", cwd=p)
        self.write("g/.claude/settings.json", '{"permissions": {"ask": []}}\n')  # a grant removed the rule
        self.assertIn("Bash(git push:*)", committed_text(".claude/settings.json", root=p))

class QuickScopeTest(Base):
    """E14-T01: quick.sh tells the qa.conf commands which files the staged change touches."""

    def scope(self, p):
        self.set_conf("p", QUICK_TEST_CMD=r"printf '%s|%s|%s' \"\$QUICK_ALL\" \"\$CHANGED_SH\" \"\$CHANGED_PY\" > scope.out")
        r = self.run_cmd(".devflow/scripts/quick.sh", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)
        all_, sh_, py_ = self.read("p/scope.out").split("|")
        return all_, set(sh_.split()), set(py_.split())

    def test_E14_C1_staged_files_are_sorted_into_shell_and_python(self):
        p = self.project("p")
        self.write("p/a.py", "x = 1\n")
        self.write("p/b.sh", "true\n")
        self.write("p/.devflow/scripts/hooks/pre-commit", "true\n")
        self.write("p/notes.md", "x\n")
        self.git("add", "-A", cwd=p)
        all_, sh_, py_ = self.scope(p)
        self.assertEqual(all_, "0")
        self.assertEqual(py_, {"a.py"})
        self.assertEqual(sh_, {"b.sh", ".devflow/scripts/hooks/pre-commit"})

    def test_E14_C1_nothing_usable_means_everything(self):
        p = self.project("p")
        self.assertEqual(self.scope(p), ("1", set(), set()))  # nothing staged
        shutil.rmtree(os.path.join(p, ".git"))
        self.assertEqual(self.scope(p), ("1", set(), set()))  # not a git repository

    def test_E14_C1_a_deleted_file_is_not_listed(self):
        p = self.project("p")
        self.write("p/gone.py", "x = 1\n")
        self.git("add", "-A", cwd=p)
        self.git("commit", "-qm", "base", cwd=p)
        self.git("rm", "-q", "gone.py", cwd=p)
        self.write("p/kept.py", "x = 2\n")
        self.git("add", "-A", cwd=p)
        self.assertEqual(self.scope(p), ("0", set(), {"kept.py"}))

    def test_E17_C3_a_deletion_or_rename_is_in_changed_files(self):
        p = self.project("p")
        for name in ("gone.py", "old.sh"):
            self.write("p/" + name, "content of %s\n" % name * 5)
        self.git("add", "-A", cwd=p)
        self.git("commit", "-qm", "base", cwd=p)
        self.git("rm", "-q", "gone.py", cwd=p)
        self.git("mv", "old.sh", "new.sh", cwd=p)
        self.set_conf("p", STATIC_CMD=r"printf '%s' \"\$CHANGED_FILES\" > files.out")
        all_, sh_, py_ = self.scope(p)
        self.assertEqual((all_, sh_, py_), ("0", {"new.sh"}, set()))
        self.assertEqual(set(self.read("p/files.out").split()), {"gone.py", "old.sh", "new.sh"})

class QuickSelectTest(Base):
    """E14-T02: the quick layer picks the tests of what changed and falls back to the full suite."""

    def select(self):
        spec = importlib.util.spec_from_file_location("quick_select", os.path.join(REPO, "docs", "tests", "quick_select.py"))
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    def test_E14_C2_a_mapped_change_runs_only_its_tests(self):
        got = self.select().select(["docs/skills/devflow/scripts/devflow.sh"])
        self.assertIn("DevflowTest", got)
        self.assertIn("MigrateTest", got)
        self.assertNotIn("GuardTest", got)

    def test_E14_C2_anything_unmapped_or_shared_runs_everything(self):
        sel = self.select().select
        for files in (["foo.xyz"], [".devflow/qa.conf"], [".devflow/scripts/quick.sh"], ["docs/tests/test_scripts.py"],
                      ["docs/tests/quick_select.py"], ["docs/skills/devflow/scripts/devflow.sh", "foo.xyz"], []):
            with self.subTest(files=files):
                self.assertIsNone(sel(files))

    def test_E17_C4_a_markdown_change_runs_every_class_that_names_the_file(self):
        sel = self.select().select
        source = repo_text("docs", "tests", "test_scripts.py")
        classes = re.findall(r"(?ms)^class (\w+)\(.*?(?=^class |^if __name__|\Z)", source)
        bodies = re.split(r"(?m)^class \w+\(", source)[1:]
        for path in (".devflow/workflow/git-workflow.md", ".devflow/security/security.md", "AGENTS.md"):
            with self.subTest(path):
                naming = {c for c, b in zip(classes, bodies) if '"%s"' % os.path.basename(path) in b}
                self.assertTrue(naming)
                self.assertLessEqual(naming, sel([path]))
        self.assertIn("GrantsTest", sel([".devflow/workflow/git-workflow.md"]))

    SAMPLE = ("import os\n\n\ndef helper():\n    return 1\n\n\nclass Base:\n    x = 1\n\n\n"
              "class GuardTest(Base):\n    def test_a(self):\n        pass\n\n\n"
              "class QaTest(Base):\n    def test_b(self):\n        pass\n\n\n"
              "class UserTest(Base):\n    borrowed = QaTest.__dict__['test_b']\n\n\nif __name__ == '__main__':\n    pass\n")

    def test_E18_C1_a_change_inside_test_classes_selects_only_those(self):
        mod, old = self.select(), self.SAMPLE
        self.assertEqual(mod.changed_classes(old, old.replace("def test_a(self):", "def test_a2(self):")), {"GuardTest"})
        self.assertEqual(mod.changed_classes(old, old.replace("def test_b(self):\n        pass", "def test_b(self):\n        return")),
                         {"QaTest", "UserTest"})  # UserTest borrows from QaTest
        new = old.replace("if __name__", "class NewTest(Base):\n    def test_n(self):\n        pass\n\n\nif __name__")
        self.assertEqual(mod.changed_classes(old, new), {"NewTest"})
        self.assertEqual(mod.changed_classes(old, old.replace("import os\n", "import os\n# a comment\n")), set())
        self.assertEqual(mod.select(["docs/tests/test_scripts.py", ".devflow/scripts/cleanup.sh"], {"QaTest"}), {"QaTest", "CleanupTest"})
        self.assertIsNone(mod.select(["docs/tests/test_scripts.py", ".devflow/qa.conf"], {"QaTest"}))

    def test_E18_C2_a_change_outside_the_test_classes_runs_everything(self):
        mod, old = self.select(), self.SAMPLE
        for a, b in (("import os", "import re"), ("return 1", "return 2"), ("x = 1", "x = 2"), ("if __name__", "Y = 1\nif __name__"),
                     ("class QaTest", "class OtherTest"), ("def helper", "def helper(")):
            with self.subTest(b):
                self.assertNotEqual(old.replace(a, b), old)
                self.assertIsNone(mod.changed_classes(old, old.replace(a, b)))
        self.assertIsNone(mod.changed_classes(None, old))
        self.assertIsNone(mod.select(["docs/tests/test_scripts.py"], None))

    def test_E18_C1_E18_C2_the_command_compares_the_staged_file_with_the_last_commit(self):
        p = self.project("p")
        os.makedirs(self.path("p", "docs", "tests"))
        shutil.copy(os.path.join(REPO, "docs", "tests", "quick_select.py"), self.path("p", "docs", "tests"))
        self.write("p/docs/tests/test_scripts.py", self.SAMPLE)
        self.git("add", "-A", cwd=p)
        self.git("commit", "-qm", "base", cwd=p)
        self.env.update(QUICK_ALL="0", CHANGED_FILES="docs/tests/test_scripts.py")
        for a, b, expected in (("def test_a", "def test_a2", "GuardTest"), ("return 1", "return 2", "")):
            self.write("p/docs/tests/test_scripts.py", self.SAMPLE.replace(a, b))
            self.git("add", "-A", cwd=p)
            r = self.run_cmd(sys.executable, "docs/tests/quick_select.py", cwd=p, check=True)
            self.assertEqual(r.stdout, expected)

    def test_E14_C2_every_class_in_the_map_exists(self):
        mod = self.select()
        classes = set(re.findall(r"(?m)^class (\w+)\(", repo_text("docs", "tests", "test_scripts.py")))
        for names in mod.MAP.values():
            self.assertLessEqual(set(names), classes)

    def test_E14_C2_the_command_prints_a_filter_or_nothing(self):
        script = os.path.join(REPO, "docs", "tests", "quick_select.py")
        env = dict(self.env, QUICK_ALL="0", CHANGED_FILES=".devflow/scripts/cleanup.sh")
        out = subprocess.run([sys.executable, script], env=env, stdout=subprocess.PIPE, text=True).stdout.strip()
        self.assertEqual(out, "CleanupTest")
        for env in (dict(self.env, QUICK_ALL="1", CHANGED_FILES=""), dict(self.env, QUICK_ALL="0", CHANGED_FILES="foo.xyz")):
            out = subprocess.run([sys.executable, script], env=env, stdout=subprocess.PIPE, text=True).stdout.strip()
            self.assertEqual(out, "")

    def test_E14_C2_qa_conf_uses_the_selection(self):
        self.assertIn("quick_select.py", read_file(os.path.join(REPO, ".devflow", "qa.conf")))

    def test_E14_C4_E18_C4_without_a_scope_everything_runs(self):
        for extra in ({}, {"QUICK_ALL": "1", "CHANGED_FILES": "", "EPIC": "release", "EPIC_COMMITS": ""}):
            with self.subTest(extra):
                out = subprocess.run([sys.executable, os.path.join(REPO, "docs", "tests", "quick_select.py")],
                                     env=dict(self.env, **extra), stdout=subprocess.PIPE, text=True).stdout.strip()
                self.assertEqual(out, "")


class EpicScopeTest(Base):
    """E18-T02: full_qa.sh tells the qa.conf commands which files the epic changed."""

    def epic(self, epic, issue, task_issue):
        folder = "p/docs/plan/epics/%s-x/" % epic
        self.write(folder + "epic.md", "---\nid: %s\ntitle: x\nstatus: in_progress\nissue: %d\n---\n" % (epic, issue))
        self.write(folder + "tasks/T01-a.md", "---\nid: T01\nepic: %s\ntitle: a\nstatus: in_progress\nissue: %d\n---\n" % (epic, task_issue))

    def commit(self, message, **files):
        for name, text in files.items():
            self.write("p/" + name.replace("_dot_", "."), text)
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-qm", message, cwd=self.p)

    def ready(self):
        self.p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD=r"printf '%s|%s|%s|%s' \"\$QUICK_ALL\" \"\$CHANGED_FILES\" \"\$CHANGED_SH\" \"\$CHANGED_PY\" > scope.out")
        self.write("p/.gitignore", "scope.out\ndocs/logs/\n")
        self.epic("E01", 5, 6)
        self.epic("E02", 7, 8)
        self.commit("#1 Plan", old_dot_sh="true\n")

    def scope(self, label):
        self.run_cmd(".devflow/scripts/full_qa.sh", label, cwd=self.p)
        all_, files, sh_, py_ = self.read("p/scope.out").split("|")
        return (all_, set(files.split()), set(sh_.split()), set(py_.split())), self.read("p/docs/logs/qa/%s.md" % label)

    def test_E18_C3_E18_C6_the_gate_gets_the_files_of_its_epic(self):
        self.ready()
        self.commit("#6 Add a", a_dot_py="x = 1\n")
        self.commit("#8 Add b", b_dot_py="x = 1\n")
        self.commit("#66 Not issue 6", c_dot_py="x = 1\n")
        self.git("rm", "-q", "old.sh", cwd=self.p)
        self.commit("Close the epic\n\n#5", new_dot_sh="true\n")
        got, report = self.scope("E01")
        self.assertEqual(got, ("0", {"a.py", "old.sh", "new.sh"}, {"new.sh"}, {"a.py"}))
        self.assertRegex(report, r"(?m)^- scope: 3 files changed by E01$")
        self.assertEqual(self.scope("E02")[0], ("0", {"b.py"}, set(), {"b.py"}))

    def test_E18_C4_E18_C6_no_epic_or_no_commit_means_everything(self):
        self.ready()
        self.commit("#6 Add a", a_dot_py="x = 1\n")
        self.env.update(QUICK_ALL="0", CHANGED_FILES="a.py", CHANGED_PY="a.py", EPIC_COMMITS="x")  # left over from a caller
        for label in ("release", "manual", "E02", "E09"):
            with self.subTest(label):
                got, report = self.scope(label)
                self.assertEqual(got, ("1", set(), set(), set()))
                self.assertRegex(report, r"(?m)^- scope: everything")

    def test_E18_C4_a_shallow_clone_means_everything(self):
        self.ready()
        self.commit("#6 Add a", a_dot_py="x = 1\n")
        self.git("clone", "-q", "--depth", "1", "file://" + self.p, self.path("q"))
        r = self.run_cmd(sys.executable, ".devflow/scripts/verify.py", "scope", "E01", cwd=self.path("q"), check=True)
        self.assertEqual(r.stdout.strip(), "")

    def test_E18_C5_the_tests_of_the_epics_criteria_are_always_selected(self):
        self.ready()
        shutil.copy(os.path.join(REPO, "docs", "tests", "quick_select.py"), self.path("p", "quick_select.py"))
        sample = QuickSelectTest.SAMPLE
        os.makedirs(self.path("p", "docs", "tests"))
        shutil.move(self.path("p", "quick_select.py"), self.path("p", "docs", "tests", "quick_select.py"))
        self.write("p/docs/tests/test_scripts.py", sample)
        self.commit("#1 Tests")
        self.set_conf("p", QUICK_TEST_CMD="python3 docs/tests/quick_select.py > select.out")
        self.commit("#1 Conf")
        self.write("p/docs/tests/test_scripts.py", sample.replace("def test_a", "def test_a2"))
        self.write("p/.devflow/scripts/cleanup.sh", "true\n")
        self.commit("#6 Change a test class and a script")
        self.run_cmd(".devflow/scripts/full_qa.sh", "E01", cwd=self.p)
        self.assertEqual(set(self.read("p/select.out").split(" or ")), {"CleanupTest", "GuardTest", "E01_C"})
        self.write("p/docs/tests/test_scripts.py", sample.replace("return 1", "return 2"))
        self.commit("#6 Change the shared part")
        self.run_cmd(".devflow/scripts/full_qa.sh", "E01", cwd=self.p)
        self.assertEqual(self.read("p/select.out"), "")

    def test_E18_C5_the_filtered_gate_writes_the_results_for_the_evidence(self):
        conf = re.search(r"(?m)^QUICK_TEST_CMD='([^']*)'", repo_text(".devflow", "qa.conf")).group(1)
        for branch in conf.split("else"):
            self.assertIn("--junitxml=docs/logs/junit/tests.xml", branch)

class ReceiptGrantStateTest(Base):
    """E15: the local grant state of .claude/settings.json does not stop the receipt."""

    ready, stage, quick, receipt, commit = (ReceiptTest.__dict__[k] for k in ("ready", "stage", "quick", "receipt", "commit"))

    def setUp(self):
        super().setUp()
        self.marker = self.path("marker")
        self.p = self.ready("echo run >> %s" % self.marker)

    def settings(self, text):
        os.makedirs(os.path.join(self.p, ".claude"), exist_ok=True)
        with open(os.path.join(self.p, ".claude", "settings.json"), "w", encoding="utf-8") as f:
            f.write(text)

    def test_E15_C1_an_unstaged_settings_json_does_not_stop_the_receipt(self):
        self.settings("{}\n")
        self.git("add", ".claude/settings.json", cwd=self.p)
        self.git("-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", "#1 s", cwd=self.p)
        self.settings('{"permissions": {}}\n')
        self.stage()
        self.assertEqual(self.quick().returncode, 0)
        self.assertEqual(self.receipt(), self.git("write-tree", cwd=self.p))
        self.assertEqual(self.commit().returncode, 0)

    def test_E15_C2_other_unstaged_changes_still_stop_the_receipt(self):
        self.settings("{}\n")
        self.git("add", ".claude/settings.json", cwd=self.p)
        self.git("-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", "#1 s", cwd=self.p)
        self.stage()
        self.stage("b.py", "y = 1\n")
        self.stage("c.py", "z = 1\n")
        with open(os.path.join(self.p, "c.py"), "a", encoding="utf-8") as f:
            f.write("w = 2\n")
        self.assertEqual(self.quick().returncode, 0)
        self.assertIsNone(self.receipt())

    def test_E15_C2_untracked_files_and_a_staged_settings_json_with_edits_still_stop_it(self):
        self.settings("{}\n")
        self.git("add", ".claude/settings.json", cwd=self.p)
        self.git("-c", "core.hooksPath=/dev/null", "commit", "-q", "-m", "#1 s", cwd=self.p)
        self.stage()
        with open(os.path.join(self.p, "new.txt"), "w", encoding="utf-8") as f:
            f.write("u\n")
        self.quick()
        self.assertIsNone(self.receipt())
        os.remove(os.path.join(self.p, "new.txt"))
        self.settings('{"a": 1}\n')
        self.git("add", ".claude/settings.json", cwd=self.p)
        self.settings('{"a": 2}\n')
        self.quick()
        self.assertIsNone(self.receipt())

class FreezeGrantStateTest(Base):
    """E16: --freeze ignores the local grant state of .claude/settings.json and nothing else."""

    def frozen(self):
        p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD="true")
        self.write("p/.claude/settings.json", "{}\n")
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "conf", cwd=p)
        return p

    def freeze(self, p):
        return self.run_cmd(".devflow/scripts/full_qa.sh", "--freeze", "E01", cwd=p)

    def test_E16_C1_an_unstaged_settings_json_does_not_stop_the_freeze(self):
        p = self.frozen()
        self.write("p/.claude/settings.json", '{"permissions": {}}\n')
        r = self.freeze(p)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("epic-E01-rc", self.git("tag", cwd=p))

    def test_E16_C2_other_changes_still_stop_the_freeze(self):
        p = self.frozen()
        self.write("p/other.txt", "x\n")
        self.assertNotEqual(self.freeze(p).returncode, 0)
        os.remove(os.path.join(p, "other.txt"))
        self.write("p/.claude/settings.json", '{"a": 1}\n')
        self.git("add", ".claude/settings.json", cwd=p)
        self.assertNotEqual(self.freeze(p).returncode, 0)
        self.assertEqual(self.git("tag", cwd=p), "")


class InstallSettingsTest(Base):
    """E17-T01: the grants and private files of the kit checkout never reach a project."""

    def setUp(self):
        super().setUp()
        self.env["CLAUDE_SKILLS_DIR"] = self.path("skills")
        self.kit = self.path("kit")
        shutil.copytree(REPO, self.kit, ignore=shutil.ignore_patterns(".git", ".claude", "__pycache__", ".pytest_cache", ".ruff_cache", "tmp"))
        self.committed = json.dumps(kit_settings_json(), indent=2) + "\n"
        self.write("kit/.claude/settings.json", self.committed)
        self.git("init", "-q", ".", cwd=self.kit)
        self.git("add", "-A", cwd=self.kit)
        self.git("commit", "-q", "-m", "kit", cwd=self.kit)
        granted = json.loads(self.committed)
        granted["permissions"]["ask"] = []  # what grants.py grant all leaves, only in the working copy
        self.write("kit/.claude/settings.json", json.dumps(granted))
        self.write("kit/.claude/tasks.json", "private\n")
        self.write("kit/.claude/settings.local.json", "{}\n")

    def check_project(self, name):
        self.assertEqual(os.listdir(self.path(name, ".claude")), ["settings.json"])
        self.assertEqual(json.loads(self.read(name + "/.claude/settings.json")), json.loads(self.committed))
        self.assertNotIn("tasks.json", self.read(name + "/.devflow/manifest.tsv"))
        shown = self.run_cmd(sys.executable, ".devflow/scripts/grants.py", cwd=self.path(name), check=True).stdout
        self.assertEqual(len(re.findall(r"(?m)^\S+ +not granted ", shown)), len(shown.strip().splitlines()), shown)

    def test_E17_C1_E17_C2_no_way_of_setting_up_carries_the_grants_over(self):
        installer = os.path.join(self.kit, "docs", "install-skill.sh")
        script = self.path("skills", "devflow", "scripts", "devflow.sh")
        for name, args in (("copied", ()), ("linked", ("--link",))):
            with self.subTest(name):
                self.run_cmd(installer, "-t", "claude", *args, check=True)
                if name == "copied":
                    self.assertEqual(os.listdir(self.path("skills", "devflow", "kit", ".claude")), ["settings.json"])
                os.makedirs(self.path(name))
                self.run_cmd(script, "init", "--project", self.path(name), check=True)
                self.check_project(name)
        with self.subTest("--init"):
            os.makedirs(self.path("direct"))
            self.run_cmd(installer, "--init", self.path("direct"), check=True)
            self.check_project("direct")

    def test_E17_C1_migrate_and_update_use_the_committed_settings_too(self):
        script = os.path.join(self.kit, "docs", "skills", "devflow", "scripts", "devflow.sh")
        self.write("old/.claude/settings.json", "{}\n")
        self.run_cmd(script, "migrate", "--project", self.path("old"), "--apply", check=True)
        self.assertEqual(json.loads(self.read("old/.claude/settings.json"))["permissions"], json.loads(self.committed)["permissions"])
        os.makedirs(self.path("p"))
        self.run_cmd(script, "init", "--project", self.path("p"), check=True)
        out = self.run_cmd(script, "update", "--project", self.path("p"), check=True).stdout
        self.assertIn("0 to add, 0 to update, 0 to remove, 0 conflicts", out)

    def test_E17_C1_a_bundle_inside_a_project_uses_its_own_settings(self):
        self.write("host/.claude/settings.json", "{}\n")
        self.git("init", "-q", ".", cwd=self.path("host"))
        self.git("add", "-A", cwd=self.path("host"))
        self.env["CLAUDE_SKILLS_DIR"] = self.path("host", ".claude", "skills")
        self.run_cmd(os.path.join(self.kit, "docs", "install-skill.sh"), "-t", "claude", check=True)
        os.makedirs(self.path("p"))
        self.run_cmd(self.path("host", ".claude", "skills", "devflow", "scripts", "devflow.sh"), "init", "--project", self.path("p"), check=True)
        self.check_project("p")


if __name__ == "__main__":
    unittest.main()
