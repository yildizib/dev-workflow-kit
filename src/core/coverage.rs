//! How much of the code that an epic changed the tests reach (product document, 6.8, step 4).

/// The lines of the changed files that the tests reach, and the lines that count at all, from a
/// report in the `lcov` format. `None` when the report names none of the files: a change of
/// documents, or of what the report does not measure, has nothing to reach.
pub fn of_files(lcov: &str, files: &[String]) -> Option<(u32, u32)> {
    let (mut reached, mut counted, mut found) = (0, 0, false);
    let mut is_changed = false;
    for line in lcov.lines() {
        if let Some(path) = line.strip_prefix("SF:") {
            is_changed = files
                .iter()
                .any(|file| path == file || path.ends_with(&format!("/{file}")));
            found |= is_changed;
        } else if is_changed {
            if let Some(number) = line.strip_prefix("LF:") {
                counted += number.trim().parse().unwrap_or(0);
            } else if let Some(number) = line.strip_prefix("LH:") {
                reached += number.trim().parse().unwrap_or(0);
            }
        }
    }
    found.then_some((reached, counted))
}

/// Why the coverage is too low; `None` when it is enough. A file without lines that count has
/// nothing to reach.
pub fn problem(reached: u32, counted: u32, threshold: u32) -> Option<String> {
    let percent = f64::from(reached) * 100.0 / f64::from(counted.max(1));
    (counted > 0 && percent < f64::from(threshold)).then(|| {
        format!(
            "the tests reach {percent:.1}% of the code the epic changed ({reached} of {counted} \
             lines), and the threshold is {threshold}%"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LCOV: &str = "SF:/home/me/shop/src/a.rs\nLF:10\nLH:9\nend_of_record\n\
                        SF:src/b.rs\nLF:10\nLH:2\nend_of_record\n\
                        SF:/home/me/shop/src/ab.rs\nLF:5\nLH:0\nend_of_record\n";

    #[test]
    fn e08_t02_c2_only_the_changed_files_count() {
        let files = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
        assert_eq!(of_files(LCOV, &files(&["src/a.rs"])), Some((9, 10)));
        assert_eq!(
            of_files(LCOV, &files(&["src/a.rs", "src/b.rs"])),
            Some((11, 20))
        );
        // A file named without its folder.
        assert_eq!(of_files(LCOV, &files(&["a.rs"])), Some((9, 10)));
        assert_eq!(
            of_files(LCOV, &files(&["b.rs", "README.md"])),
            Some((2, 10))
        );
        assert_eq!(of_files(LCOV, &files(&["README.md"])), None);
        assert_eq!(of_files("", &files(&["src/a.rs"])), None);
    }

    #[test]
    fn e08_t02_c2_the_threshold_is_a_floor() {
        assert_eq!(problem(8, 10, 80), None);
        assert_eq!(problem(0, 0, 80), None);
        let why = problem(79, 100, 80).unwrap();
        assert!(
            why.contains("79.0%") && why.contains("threshold is 80%"),
            "{why}"
        );
    }
}
