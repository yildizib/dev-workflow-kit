"""Tests for the kit's own scripts (standard library only).

Run from the repository root:  python3 -m unittest discover -s tests
Every test works in a temporary directory; nothing outside it is touched.
"""
import json, os, re, shutil, subprocess, sys, tempfile, time, unittest

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
GUARD = os.path.join(REPO, "scripts", "hooks", "claude-guard.py")
DEVFLOW = os.path.join(REPO, "skills", "devflow", "scripts", "devflow.sh")
INSTALLER = os.path.join(REPO, "install-skill.sh")


def repo_text(*parts):
    with open(os.path.join(REPO, *parts), encoding="utf-8") as f:
        return f.read()


def read_file(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def markdown_files():
    found = [os.path.join(REPO, "README.md"), os.path.join(REPO, "AGENTS.md"), os.path.join(REPO, "skills", "devflow", "SKILL.md")]
    for d, _, files in os.walk(os.path.join(REPO, "docs")):
        found += [os.path.join(d, f) for f in files if f.endswith(".md")]
    return found


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = os.path.realpath(tempfile.mkdtemp(prefix="devflow-test-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_") and k != "TEST_DIRS"}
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
        shutil.copytree(os.path.join(REPO, "scripts"), os.path.join(p, "scripts"),
                        ignore=shutil.ignore_patterns("__pycache__"))
        self.git("init", "-q", "-b", branch, ".", cwd=p)
        self.git("add", "-A", cwd=p)
        self.git("commit", "-q", "-m", "init", cwd=p)
        return p

    def set_conf(self, name, **values):
        with open(self.path(name, "scripts", "qa.conf"), "a", encoding="utf-8") as f:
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
        with open(os.path.join(REPO, ".claude", "settings.json"), encoding="utf-8") as f:
            ask = json.load(f)["permissions"]["ask"]
        for c in ("gh pr edit", "gh pr comment", "gh issue comment", "gh issue reopen", "glab mr update", "glab mr note",
                  "glab issue note", "glab issue reopen"):
            with self.subTest(c):
                self.assertIn("Bash(%s:*)" % c, ask)


class SingleAgentTest(Base):
    def hook_for(self, tool):
        """Commands .claude/settings.json runs before the given tool."""
        with open(os.path.join(REPO, ".claude", "settings.json"), encoding="utf-8") as f:
            groups = json.load(f)["hooks"]["PreToolUse"]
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
        self.assertEqual(self.run_cmd("scripts/hooks/pre-commit", cwd=p).returncode, 1)


    def test_E02_C6_pre_commit_accepts_the_same_branch_names(self):
        p = self.project("p")
        for name, ok in (("feature/3/Bad_Name", False), ("feature/3/ok-1", True), ("hotfix/4/fix-login", True),
                         ("release/1.2.0", True), ("hotfix/four", False), ("wip/3/name", False)):
            with self.subTest(name):
                self.git("switch", "-q", "-C", name, cwd=p)
                self.assertEqual(self.run_cmd("scripts/hooks/pre-commit", cwd=p).returncode == 0, ok)

    def test_E02_C17_commit_msg_needs_the_issue_number_of_the_branch(self):
        p = self.project("p")
        msg = self.write("p/msg", "no number\n")
        self.git("switch", "-q", "-c", "feature/7/x", cwd=p)
        r = self.run_cmd("scripts/hooks/commit-msg", msg, cwd=p)
        self.assertEqual(r.returncode, 1)
        self.assertIn("#7", r.stdout)
        for text, rc in (("#7 ok\n", 0), ("fix #7\n", 0), ("#70 other issue\n", 1)):
            with self.subTest(text):
                self.write("p/msg", text)
                self.assertEqual(self.run_cmd("scripts/hooks/commit-msg", msg, cwd=p).returncode, rc)
        self.git("switch", "-q", "main", cwd=p)
        self.write("p/msg", "no number\n")
        self.assertEqual(self.run_cmd("scripts/hooks/commit-msg", msg, cwd=p).returncode, 0)

    def test_E02_C17_pre_push_blocks_main_and_develop_only(self):
        p = self.project("p")
        for ref, rc in (("refs/heads/main", 1), ("refs/heads/develop", 1), ("refs/heads/feature/1/x", 0), ("refs/tags/v1", 0)):
            with self.subTest(ref):
                r = self.run_cmd("scripts/hooks/pre-push", "origin", "url", cwd=p, stdin="refs/heads/x a %s b\n" % ref)
                self.assertEqual(r.returncode, rc)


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
        self.git("config", "core.hooksPath", "scripts/hooks", cwd=p)
        r = self.run_cmd("git", "merge", "--no-edit", "main", cwd=p)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertEqual(len(self.git("log", "-1", "--format=%P", cwd=p).split()), 2)
        self.write("p/c.txt", "c\n")
        self.git("add", "c.txt", cwd=p)
        self.assertNotEqual(self.run_cmd("git", "commit", "-q", "-m", "no number", cwd=p).returncode, 0)


class QaTest(Base):
    def test_quick_layer_without_commands_is_not_green(self):
        r = self.run_cmd("scripts/quick.sh", cwd=self.project("p"))
        self.assertNotEqual(r.returncode, 0)
        self.assertNotIn("GREEN", r.stdout)

    def test_full_qa_without_any_test_step_is_red(self):
        p = self.project("p")
        self.set_conf("p", STATIC_CMD="true")
        self.assertNotEqual(self.run_cmd("scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("RESULT: RED", self.read("p/logs/qa/manual.md"))

    def test_full_qa_with_a_passing_test_step_is_green(self):
        p = self.project("p")
        self.set_conf("p", QUICK_TEST_CMD="true")
        self.assertEqual(self.run_cmd("scripts/quick.sh", cwd=p).returncode, 0)
        self.assertEqual(self.run_cmd("scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("RESULT: GREEN", self.read("p/logs/qa/manual.md"))


    def test_E02_C13_setup_runs_first_and_a_failing_setup_is_red(self):
        self.assertIn("SETUP_CMD", repo_text("scripts", "qa.conf"))
        p = self.project("p")
        self.set_conf("p", SETUP_CMD="touch ran-setup", QUICK_TEST_CMD="test -f ran-setup")
        self.assertEqual(self.run_cmd("scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        self.assertIn("setup: PASS", self.read("p/logs/qa/manual.md"))
        self.set_conf("p", SETUP_CMD="false", QUICK_TEST_CMD="true")
        self.assertNotEqual(self.run_cmd("scripts/full_qa.sh", "manual", cwd=p).returncode, 0)
        report = self.read("p/logs/qa/manual.md")
        self.assertIn("setup: FAIL", report)
        self.assertIn("RESULT: RED", report)


    def test_E02_C20_projects_side_by_side_can_freeze_the_same_epic(self):
        reports = []
        for name in ("one", "two"):
            p = self.project(name)
            self.set_conf(name, QUICK_TEST_CMD="true")
            self.git("add", "-A", cwd=p)
            self.git("commit", "-q", "-m", "conf", cwd=p)
            r = self.run_cmd("scripts/full_qa.sh", "--freeze", "E01", cwd=p)
            self.assertEqual(r.returncode, 0, r.stdout)
            reports.append(os.path.join(p, "logs", "qa", "E01.md"))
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
        self.assertNotEqual(self.run_cmd("scripts/full_qa.sh", "--freeze", "E01", cwd=p).returncode, 0)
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
        return self.run_cmd("scripts/cleanup.sh", *args, cwd=self.p).stdout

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
        self.git("config", "core.hooksPath", "scripts/hooks", cwd=p)
        return p

    def stage(self, rel="a.py", text="x = 1\n", cwd=None):
        cwd = cwd or self.p
        with open(os.path.join(cwd, rel), "w", encoding="utf-8") as f:
            f.write(text)
        self.git("add", rel, cwd=cwd)

    def quick(self, cwd=None):
        return self.run_cmd("scripts/quick.sh", cwd=cwd or self.p)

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
        self.assertIn("scripts/quick.sh", r.stdout)
        self.quick()
        self.stage("b.py", "y = 2\n")  # staged content changed after the run
        r = self.commit()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("scripts/quick.sh", r.stdout)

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

    def test_commits_during_a_rebase_need_no_receipt(self):
        self.stage()
        os.makedirs(os.path.join(self.p, self.git("rev-parse", "--git-path", "rebase-merge", cwd=self.p)))
        r = self.commit()
        self.assertEqual(r.returncode, 0, r.stdout)


    def test_E02_C10_plan_and_devflow_files_need_no_receipt(self):
        self.write("p/.devflow/manifest.tsv", "abc\tdocs/x.md\n")
        self.write("p/plan/epics/E01-x/evidence.json", "{}\n")
        self.git("add", "-A", cwd=self.p)
        r = self.commit()
        self.assertEqual(r.returncode, 0, r.stdout)
        self.write("p/plan/epics/E01-x/evidence.json", "{\"a\": 1}\n")
        self.git("add", "-A", cwd=self.p)
        self.stage()
        self.assertNotEqual(self.commit().returncode, 0, "a code file next to them still needs a receipt")


class VerifyTest(Base):
    def task(self, issue):
        p = self.project("p")
        self.write("p/plan/epics/E01-x/tasks/t1.md",
                   "---\nid: T1\nissue: %s\nstatus: in_progress\nbranch: feature/5/x   # feature/<no>/<text>\n"
                   "pr:   # none yet\n---\n- E01-C1: works\n" % issue)
        self.write("p/qa_tests/test_a.py", "def test_E01_C1_works(): pass\n")
        return p

    def audit(self, p):
        return self.run_cmd(sys.executable, "scripts/verify.py", "audit", cwd=p).stdout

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
                self.write("p/plan/epics/E01-x/tasks/t1.md",
                           "---\nid: T1\nissue: 5\nstatus: in_progress\nbranch: %s\npr:\n---\n- E01-C1: works\n" % branch)
                self.assertEqual("branch name violates" in self.audit(p), flagged)
                shutil.rmtree(p)


    def test_E02_C6_audit_accepts_the_release_names_the_hooks_accept(self):
        p = self.task("5")
        self.git("switch", "-q", "-c", "release/1.0-rc1", cwd=p)
        self.assertEqual(self.run_cmd("scripts/hooks/pre-commit", cwd=p).returncode, 0)
        self.assertNotIn("branch name violates", self.audit(p))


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
        self.assertEqual(self.git("config", "core.hooksPath", cwd=self.path("wt")), "scripts/hooks")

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
        self.change_kit("docs/qa/bug-fixing.md")
        self.init(script)
        out = self.update(script)
        self.assertRegex(out, r"UPDATE +docs/qa/bug-fixing\.md")
        self.assertNotIn("CONFLICT", out)

    def test_update_adds_updates_and_reports_conflicts(self):
        script = self.install()
        self.init(script)
        self.change_kit("docs/qa/bug-fixing.md")
        self.change_kit("docs/qa/test-structure.md")
        self.write("p/docs/qa/test-structure.md", "mine\n")
        self.write("p/scripts/qa.conf", "mine\n")
        self.update(script)
        self.assertNotIn("new kit content", self.read("p/docs/qa/bug-fixing.md"))
        self.update(script, "--apply")
        self.assertIn("new kit content", self.read("p/docs/qa/bug-fixing.md"))
        self.assertEqual(self.read("p/docs/qa/test-structure.md"), "mine\n")
        self.assertIn("new kit content", self.read("p/docs/qa/test-structure.md.new"))
        self.assertEqual(self.read("p/scripts/qa.conf"), "mine\n")

    def test_update_removes_files_dropped_from_the_kit(self):
        script = self.install()
        self.init(script)
        for f in ("trial-results.md", "bug-fixing.md"):
            os.remove(os.path.join(self.kit, "docs", "qa", f))
        self.write("p/docs/qa/bug-fixing.md", "mine\n")
        self.assertRegex(self.update(script), r"REMOVE +docs/qa/trial-results\.md")
        self.assertTrue(os.path.exists(self.path("p/docs/qa/trial-results.md")))
        self.update(script, "--apply")
        self.assertFalse(os.path.exists(self.path("p/docs/qa/trial-results.md")))
        self.assertEqual(self.read("p/docs/qa/bug-fixing.md"), "mine\n")

    def test_E02_C5_update_refreshes_plan_templates_but_not_epics(self):
        script = self.install()
        self.init(script)
        self.write("p/plan/epics/E09-mine/epic.md", "mine\n")
        self.change_kit("plan/_templates/task.md")
        out = self.update(script)
        self.assertRegex(out, r"UPDATE +plan/_templates/task\.md")
        self.assertNotIn("plan/epics/E09", out)
        self.assertEqual(self.read("p/plan/epics/E09-mine/epic.md"), "mine\n")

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

    def test_E02_C14_installer_and_devflow_ship_the_same_items(self):
        installer = re.search(r'^KIT_ITEMS="([^"]*)"', repo_text("install-skill.sh"), re.M).group(1).split()
        helper = re.search(r'^ITEMS="([^"]*)"', repo_text("skills", "devflow", "scripts", "devflow.sh"), re.M).group(1).split()
        self.assertEqual(set(installer) - {"VERSION"}, set(helper))

    def test_E02_C11_update_adds_missing_project_owned_files(self):
        script = self.install()
        self.init(script)
        for rel in ("docs/project-profile.md", "scripts/qa.conf"):
            os.remove(self.path("p", rel))
        out = self.update(script)
        self.assertRegex(out, r"ADD +docs/project-profile\.md")
        self.assertRegex(out, r"ADD +scripts/qa\.conf")
        self.update(script, "--apply")
        self.assertTrue(os.path.exists(self.path("p", "docs", "project-profile.md")))
        self.assertTrue(os.path.exists(self.path("p", "scripts", "qa.conf")))
        self.assertNotIn("ADD", self.update(script))

    def test_E02_C7_init_points_out_a_missing_develop_branch(self):
        p = self.project("p")
        self.assertRegex(self.init(DEVFLOW), r"ATTENTION.*develop")
        self.git("branch", "develop", cwd=p)
        self.assertNotRegex(self.init(DEVFLOW), r"ATTENTION.*develop")

    def test_installer_help_shows_only_the_help_text(self):
        self.assertNotIn("set -euo", self.run_cmd(INSTALLER, "-h").stdout)


class GrantsTest(Base):
    """scripts/grants.py and the proof checks of the Claude guard."""

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        os.makedirs(self.path("p/.claude"))
        shutil.copy(os.path.join(REPO, ".claude", "settings.json"), self.path("p/.claude/settings.json"))
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "settings", cwd=self.p)
        self.git("init", "-q", "--bare", self.path("r.git"))
        self.git("remote", "add", "origin", self.path("r.git"), cwd=self.p)
        self.git("checkout", "-q", "-b", "feature/7/x", cwd=self.p)
        self.git("push", "-q", "-u", "origin", "feature/7/x", cwd=self.p)
        self.head = self.git("rev-parse", "HEAD", cwd=self.p)
        self.env["PATH"] = self.path("bin") + os.pathsep + self.env["PATH"]
        self.gh({})

    def settings(self):
        return json.loads(self.read("p/.claude/settings.json"))

    def grants(self, *args, tty=True):
        cmd = [sys.executable, "scripts/grants.py", *args]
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
        return self.run_cmd(sys.executable, GUARD, stdin=json.dumps({"cwd": self.p, "tool_input": {"command": command}}))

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
        self.assertIn("Bash(git push:*)", self.settings()["permissions"]["ask"])
        self.grants("revoke", "all")
        self.assertEqual(set(self.settings()["permissions"]["ask"]), set(before["permissions"]["ask"]))
        self.assertNotEqual(self.grants("grant", "git-push").returncode, 0)

    def test_E03_C3_the_agent_cannot_grant(self):
        for c in ("python3 scripts/grants.py grant all", "scripts/grants.py revoke cleanup",
                  "cd /x && ./scripts/grants.py grant pr-merge", "bash -c 'python3 scripts/grants.py grant all'"):
            self.assertEqual(self.guard(c).returncode, 2, c)
        self.assertSilent("python3 scripts/grants.py")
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

    def test_E03_C4_E03_C5_issue_close_needs_a_merged_pr(self):
        self.gh([{"headRefName": "feature/7/x"}])
        self.assertSilent("gh issue close 7")
        self.assertAsks("gh issue close 70")
        self.gh([])
        self.assertAsks("gh issue close 7")

    def test_E03_C6_cleanup_apply_is_in_the_ask_list(self):
        self.assertIn("Bash(scripts/cleanup.sh --apply:*)", self.settings()["permissions"]["ask"])
        self.grants("grant", "cleanup")
        self.assertNotIn("cleanup.sh", self.read("p/.claude/settings.json"))

    def test_E03_C7_permissions_are_documented(self):
        self.assertIn("## `/devflow permissions`", repo_text("skills", "devflow", "SKILL.md"))
        for parts in (("AGENTS.md",), ("docs", "workflow", "git-workflow.md")):
            self.assertIn("scripts/grants.py", repo_text(*parts))

    def test_E03_C8_e02_plan_matches_reality(self):
        task = repo_text("plan", "epics", "E02-review-fixes", "tasks", "T01-review-fixes.md")
        self.assertRegex(task, r"(?m)^status: completed$")
        self.assertRegex(task, r"(?m)^pr: 8$")


class ReviewDocsTest(Base):
    """E02: directives, plan files and configuration agree with the scripts."""

    def test_E02_C1_docs_use_answers_that_approve_accepts(self):
        for path in markdown_files():
            for answer in re.findall(r"verify\.py approve \S+ (\S+)", read_file(path)):
                for word in answer.strip("`.,)").split("|"):
                    self.assertIn(word, ("yes", "no", "y", "n"), path)

    def test_E02_C2_e01_plan_matches_reality(self):
        task = repo_text("plan", "epics", "E01-test-receipt", "tasks", "T01-test-receipt.md")
        self.assertRegex(task, r"(?m)^status: completed$")
        self.assertRegex(task, r"(?m)^pr: #?\d+")
        p = self.path("p")
        for d in ("plan", "scripts", "tests"):
            shutil.copytree(os.path.join(REPO, d), os.path.join(p, d), ignore=shutil.ignore_patterns("__pycache__"))
        r = self.run_cmd(sys.executable, "scripts/verify.py", "audit", "--epic", "E01", "--strict", cwd=p)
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
        for rel in (("README.md",), ("skills", "devflow", "SKILL.md")):
            text = repo_text(*rel)
            self.assertNotIn("`plan/` or `logs/`", text)
            self.assertNotIn("`scripts/qa.conf`, `plan/`, `logs/`", text)
            self.assertIn("plan/epics", text)

    def test_E02_C7_develop_is_required_everywhere(self):
        workflow = repo_text("docs", "workflow", "git-workflow.md")
        self.assertIn("`develop` is required", workflow)
        self.assertNotIn("otherwise `main`", workflow)
        self.assertNotIn("<integration-branch>", workflow)
        self.assertIn("develop...HEAD", repo_text(".github", "pull_request_template.md"))
        self.assertIn("default branch to `develop`", repo_text("skills", "devflow", "SKILL.md"))

    def test_E02_C11_the_profile_is_written_in_one_place(self):
        holders = [os.path.relpath(p, REPO) for p in markdown_files() if "Targeted test command:" in read_file(p)]
        self.assertEqual(holders, [os.path.join("docs", "project-profile.md")])

    def test_E02_C13_setup_command_is_documented(self):
        self.assertIn("SETUP_CMD", repo_text("docs", "qa", "epic-qa-gate.md"))
        self.assertIn("SETUP_CMD", repo_text("skills", "devflow", "SKILL.md"))
        self.assertIn("Setup command", repo_text("docs", "project-profile.md"))

    def test_E02_C8_squash_merge_and_branch_delete(self):
        text = repo_text("docs", "workflow", "git-workflow.md")
        self.assertIn("fails after a squash merge", text)
        self.assertNotIn("git branch -d feature/42/message-pagination", text)

    def test_E02_C9_agents_md_states_the_daily_order(self):
        rule = [l for l in repo_text("AGENTS.md").splitlines() if l.startswith("2. **On every change:**")][0]
        self.assertRegex(rule, r"git add.*scripts/quick\.sh.*git commit")

    def test_E02_C15_gitignore_keeps_the_gradle_wrapper(self):
        p = self.path("p")
        os.makedirs(p)
        shutil.copy(os.path.join(REPO, ".gitignore"), p)
        self.git("init", "-q", ".", cwd=p)
        self.assertEqual(self.run_cmd("git", "check-ignore", "-q", "gradle/wrapper/gradle-wrapper.jar", cwd=p).returncode, 1)
        self.assertEqual(self.run_cmd("git", "check-ignore", "-q", "libs/app.jar", cwd=p).returncode, 0)

    def test_E02_C18_readme_says_the_kit_does_not_run_its_own_gate(self):
        self.assertIn("does not run its own", repo_text("README.md"))


class EvidenceTest(Base):
    """E02-C17: full_qa.sh --freeze and the verify.py evidence, approve and close commands, end to end."""

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
        self.write("p/plan/epics/E01-x/epic.md", "---\nid: E01\ntitle: x\nstatus: in_progress\nissue: 3\n---\n")
        self.write("p/plan/epics/E01-x/tasks/T01.md",
                   "---\nid: T01\nepic: E01\ntitle: x\nstatus: completed\nissue: 3\nbranch: feature/3/x\npr: 4\n---\n"
                   "- E01-C1: works\n- E01-C2 [manual]: reads well\n")
        self.write("p/tests/test_a.py", "def test_E01_C1_works(): pass\n")
        self.write("p/tests/make_junit.sh",
                   "mkdir -p logs/junit\n"
                   "echo '<testsuite><testcase classname=\"t\" name=\"test_E01_C1_works\"/></testsuite>' > logs/junit/r.xml\n")
        self.set_conf("p", QUICK_TEST_CMD="bash tests/make_junit.sh", JUNIT_GLOB="logs/junit/*.xml", TEST_DIRS="tests")
        self.git("add", "-A", cwd=self.p)
        self.git("commit", "-q", "-m", "plan and tests", cwd=self.p)

    def freeze(self):
        r = self.run_cmd("scripts/full_qa.sh", "--freeze", "E01", cwd=self.p)
        self.assertEqual(r.returncode, 0, r.stdout)
        report = self.path("p", "logs", "qa", "E01.md")
        for _ in range(150):
            if os.path.exists(report) and "RESULT:" in read_file(report):
                return read_file(report)
            time.sleep(0.2)
        self.fail("full QA did not finish:\n" + r.stdout)

    def verify(self, *args):
        return self.run_cmd(sys.executable, "scripts/verify.py", *args, cwd=self.p, stdin="")

    def evidence(self):
        return json.loads(self.read("p/plan/epics/E01-x/evidence.json"))["criteria"]

    def test_E02_C17_freeze_tags_runs_in_a_copy_and_links_the_evidence(self):
        report = self.freeze()
        self.assertIn("RESULT: GREEN", report)
        self.assertIn("evidence-linking: PASS", report)
        self.git("rev-parse", "--verify", "refs/tags/epic-E01-rc", cwd=self.p)
        crit = self.evidence()
        self.assertEqual(crit["E01-C1"]["result"], "GREEN")
        self.assertEqual(crit["E01-C2"]["result"], "EMPTY")
        self.assertTrue(os.path.exists(self.path("p/plan/epics/E01-x/verification.md")))

    def test_E02_C17_approve_accepts_only_manual_criteria_and_real_answers(self):
        self.freeze()
        self.assertEqual(self.verify("approve", "E01-C1", "yes").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C9", "yes").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C2", "evet").returncode, 2)
        self.assertEqual(self.verify("approve", "E01-C2", "yes", "--note", "ok").returncode, 0)
        self.assertEqual(self.evidence()["E01-C2"]["result"], "GREEN")

    def test_E02_C17_close_needs_the_manual_answers_then_completes_the_epic(self):
        self.freeze()
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 3, r.stdout)
        self.assertIn("E01-C2", r.stdout)
        self.assertNotRegex(self.read("p/plan/epics/E01-x/epic.md"), r"(?m)^status: completed")
        self.verify("approve", "E01-C2", "yes")
        r = self.verify("close", "E01")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("EPIC CLOSED", r.stdout)
        self.assertRegex(self.read("p/plan/epics/E01-x/epic.md"), r"(?m)^status: completed")


if __name__ == "__main__":
    unittest.main()
