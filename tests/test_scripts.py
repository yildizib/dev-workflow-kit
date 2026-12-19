"""Tests for the kit's own scripts (standard library only).

Run from the repository root:  python3 -m unittest discover -s tests
Every test works in a temporary directory; nothing outside it is touched.
"""
import json, os, shutil, subprocess, sys, tempfile, unittest

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
GUARD = os.path.join(REPO, "scripts", "hooks", "claude-guard.py")
DEVFLOW = os.path.join(REPO, "skills", "devflow", "scripts", "devflow.sh")
INSTALLER = os.path.join(REPO, "install-skill.sh")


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


class CleanupTest(Base):
    BRANCH = "feature/9/work"

    def setUp(self):
        super().setUp()
        self.p = self.project("p")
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

    def test_installer_help_shows_only_the_help_text(self):
        self.assertNotIn("set -euo", self.run_cmd(INSTALLER, "-h").stdout)


if __name__ == "__main__":
    unittest.main()
