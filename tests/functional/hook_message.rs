use crate::hook_branches::{assert_stopped, git, project};

#[test]
fn e03_t02_c1_a_commit_without_the_id_of_its_branch_is_stopped() {
    let dir = project("message-id").unwrap();
    for (branch, id) in [
        ("feature/E03-T02-card", "E03-T02"),
        ("epic/E03-payment", "E03"),
        ("hotfix/E09-crash", "E09"),
    ] {
        dir.git(&["checkout", "--quiet", "-b", branch, "develop"])
            .unwrap();
        let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
        let commit = |message: &str| {
            let args = ["commit", "--quiet", "--allow-empty", "--message", message];
            git(&dir, &args)
        };
        let output = commit("Add a card").unwrap();
        assert_stopped(&dir, &output, &format!("`{id}: <what"), &head).unwrap();
        let output = commit(&format!("{id}: Add a card")).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
}

#[test]
fn e03_t02_c1_a_merge_and_a_document_branch_need_no_id() {
    let dir = project("message-merge").unwrap();
    let empty = ["commit", "--quiet", "--allow-empty", "--message"];
    dir.git(&["checkout", "--quiet", "-b", "docs/idea"])
        .unwrap();
    let output = git(&dir, &[&empty[..], &["Write an idea down"]].concat()).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let feature = "feature/E03-T02-card";
    dir.git(&["checkout", "--quiet", "-b", feature, "develop"])
        .unwrap();
    let output = git(&dir, &["merge", "--no-ff", "--no-edit", "docs/idea"]).unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn e03_t02_c2_a_commit_of_the_agent_without_its_tag_is_stopped() {
    let dir = project("message-tag").unwrap();
    dir.git(&["checkout", "--quiet", "-b", "feature/E03-T02-card"])
        .unwrap();
    let head = dir.git_answer(&["rev-parse", "HEAD"]).unwrap();
    let commit = |end: &str, is_agent: bool| {
        let mut command = dir.command("git", dir.path());
        command
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(["commit", "--quiet", "--allow-empty"])
            .args(["--message=E03-T02: Add a card", "--message", end]);
        if is_agent {
            command.env("CLAUDE_CODE_CHILD_SESSION", "1");
        }
        command.output()
    };
    let output = commit("done", true).unwrap();
    assert_stopped(&dir, &output, "AI-<vendor>-<model>", &head).unwrap();
    for (end, is_agent) in [("AI-Anthropic-claude-opus-5-5", true), ("done", false)] {
        let output = commit(end, is_agent).unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    }
}
