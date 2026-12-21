use std::fs;
use std::io;

use crate::repository::TempDir;

fn project(name: &str) -> io::Result<TempDir> {
    let dir = TempDir::new(name)?;
    dir.git(&["init", "--quiet"])?;
    Ok(dir)
}

fn product(dir: &TempDir, args: &[&str]) -> io::Result<(Option<i32>, String)> {
    let args: Vec<_> = ["product"].iter().chain(args).copied().collect();
    let output = dir.devflow(dir.path(), &args)?;
    assert!(output.stderr.is_empty(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output.status.code(), text))
}

#[test]
fn e04_t05_c1_start_writes_the_questions_and_overwrites_nothing() {
    let dir = project("product-start").unwrap();
    let (code, text) = product(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("not written yet"), "{text}");
    assert!(
        text.contains("Next step: `devflow product start`"),
        "{text}"
    );

    let (code, text) = product(&dir, &["start"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("Next step: ask the developer"), "{text}");
    let file = dir.path().join("docs/product.md");
    let frame = fs::read_to_string(&file).unwrap();
    for part in [
        "User",
        "Problem",
        "First release",
        "Out of scope",
        "Success measure",
        "Critical core",
    ] {
        assert!(frame.contains(&format!("\n## {part}\n\n<!-- ")), "{frame}");
    }

    fs::write(&file, "mine").unwrap();
    let (code, text) = product(&dir, &["start"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("exists already and stays"), "{text}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "mine");
}

#[test]
fn e04_t05_c2_only_a_complete_file_is_recorded_as_approved() {
    let dir = project("product-check").unwrap();
    let (code, text) = product(&dir, &["check", "--approved"]).unwrap();
    assert_eq!(code, Some(1), "{text}");
    assert!(!dir.path().join("docs").exists());

    product(&dir, &["start"]).unwrap();
    let file = dir.path().join("docs/product.md");
    let frame = fs::read_to_string(&file).unwrap();
    let nearly = frame.replacen("-->\n", "-->\nAn answer.\n", 5);
    fs::write(&file, &nearly).unwrap();
    for args in [&["check"][..], &["check", "--approved"]] {
        let (code, text) = product(&dir, args).unwrap();
        assert_eq!(code, Some(1), "{text}");
        let expected = "docs/product.md:30: 'Critical core' is empty: Which code";
        assert!(text.contains(expected), "{text}");
        assert_eq!(fs::read_to_string(&file).unwrap(), nearly);
    }

    let complete = nearly + "The payment.\n";
    fs::write(&file, &complete).unwrap();
    let (code, text) = product(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains("Next step: show docs/product.md to the developer"),
        "{text}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), complete);

    let (code, text) = product(&dir, &["check", "--approved"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    let approved = fs::read_to_string(&file).unwrap();
    let (_, rest) = approved.split_once("Status: accepted (20").unwrap();
    let (date, _) = rest.split_once(')').unwrap();
    assert_eq!(date.len(), "26-12-21".len(), "{approved}");
    let status = format!("Status: accepted (20{date})");
    assert_eq!(approved, complete.replace("Status: draft", &status));
    let (code, text) = product(&dir, &["check"]).unwrap();
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.contains(&format!("approved docs/product.md on 20{date}")),
        "{text}"
    );
}

#[test]
fn another_word_after_product_check_is_wrong_use() {
    let dir = project("product-words").unwrap();
    for args in [
        &["product", "check", "--yes"][..],
        &["product", "check", "--approved", "now"],
        &["product", "start", "now"],
        &["product"],
    ] {
        let output = dir.devflow(dir.path(), args).unwrap();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
}
