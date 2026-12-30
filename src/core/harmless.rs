//! The programs that only read or show something, and the few ways in which one of them still
//! writes a file or starts another program. A way that is found here is asked; every other use
//! of the program passes. Whatever cannot be read with certainty is counted as writing.

/// What a use of a harmless program can do besides reading, or `None` when it only reads.
pub(super) fn acts(program: &str, rest: &[&str], env: &[String]) -> Option<&'static str> {
    if env.iter().any(|name| !is_plain_variable(name)) {
        return Some("a variable of its environment can change which program it runs");
    }
    let found = match program {
        "sort" => rest
            .iter()
            .any(|arg| short_has(arg, "o") || long_is(arg, &["output", "compress-program"])),
        "uniq" => uniq_writes(rest),
        "tree" => rest
            .iter()
            .any(|arg| short_has(arg, "oR") || long_is(arg, &["output"])),
        "rg" => rest
            .iter()
            .any(|arg| long_is(arg, &["pre", "hostname-bin"])),
        "file" => rest
            .iter()
            .any(|arg| short_has(arg, "C") || long_is(arg, &["compile"])),
        "date" => rest
            .iter()
            .any(|arg| short_has(arg, "s") || long_is(arg, &["set"])),
        "find" => rest.iter().any(|arg| {
            [
                "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf",
                "-fls",
            ]
            .contains(arg)
        }),
        "sed" => return sed_acts(rest).then_some("it can write or run something"),
        "awk" => return awk_acts(rest).then_some("it can write or run something"),
        _ => false,
    };
    found.then_some("an option or an argument of it writes a file or starts a program")
}

/// The variables that change nothing but the look or the language of a program.
fn is_plain_variable(name: &str) -> bool {
    name.starts_with("LC_")
        || [
            "LANG", "LANGUAGE", "TZ", "NO_COLOR", "COLUMNS", "LINES", "TERM",
        ]
        .contains(&name)
}

/// A group of short options such as `-ro` that holds one of `letters`.
fn short_has(arg: &str, letters: &str) -> bool {
    arg.strip_prefix('-')
        .is_some_and(|rest| !rest.starts_with('-') && rest.chars().any(|c| letters.contains(c)))
}

/// A long option such as `--out=x` that is, or can be a short form of, one of `names`.
fn long_is(arg: &str, names: &[&str]) -> bool {
    let Some(name) = arg.strip_prefix("--") else {
        return false;
    };
    let name = name.split('=').next().unwrap_or_default();
    !name.is_empty() && names.iter().any(|full| full.starts_with(name))
}

/// `uniq IN OUT` writes OUT. The values of `-f`, `-s` and `-w` are not files.
fn uniq_writes(rest: &[&str]) -> bool {
    let mut files = 0;
    let mut words = rest.iter();
    while let Some(arg) = words.next() {
        if let Some(long) = arg.strip_prefix("--") {
            let takes = ["skip-fields", "skip-chars", "check-chars"]
                .iter()
                .any(|full| full.starts_with(long) && !long.is_empty());
            if takes && !long.contains('=') {
                words.next();
            }
        } else if arg.starts_with('-') && arg.len() > 1 {
            // The value is the next word when the option is the last letter of the group.
            let letters: Vec<char> = arg.chars().skip(1).collect();
            if let Some(at) = letters.iter().position(|c| "fsw".contains(*c))
                && at + 1 == letters.len()
            {
                words.next();
            }
        } else {
            files += 1;
        }
    }
    files > 1
}

/// The place after the `]` that closes the bracket expression that starts at `at` (after the
/// `[`), or `None` when a `delimiter` or the end of the line comes first: then the text cannot be
/// read with certainty, as with `\]`. A `]` right after `[` or `[^` is a letter; `[:x:]`, `[.x.]`,
/// `[=x=]` are skipped.
fn skip_bracket(chars: &[char], at: usize, delimiter: char) -> Option<usize> {
    let mut j = at;
    if chars.get(j) == Some(&'^') {
        j += 1;
    }
    if chars.get(j) == Some(&']') {
        j += 1;
    }
    loop {
        match chars.get(j)? {
            ']' => return Some(j + 1),
            c if *c == delimiter || *c == '\n' => return None,
            // A letter for awk, the end of the bracket for sed.
            '\\' if chars.get(j + 1) == Some(&']') => return None,
            '[' if matches!(chars.get(j + 1), Some(':' | '.' | '=')) => {
                let kind = chars[j + 1];
                let mut k = j + 2;
                while !(chars.get(k)? == &kind && chars.get(k + 1) == Some(&']')) {
                    k += 1;
                }
                j = k + 2;
            }
            _ => j += 1,
        }
    }
}

/// Whether the script of `sed`, or an option of it, writes a file or runs a program.
fn sed_acts(rest: &[&str]) -> bool {
    let mut scripts: Vec<&str> = Vec::new();
    let mut has_option_script = false;
    let mut first_word = true;
    let mut ended = false;
    let mut words = rest.iter();
    while let Some(&arg) = words.next() {
        if ended || arg == "-" || !arg.starts_with('-') {
            if first_word && !has_option_script {
                scripts.push(arg);
            }
            first_word = false;
            continue;
        }
        if arg == "--" {
            ended = true;
        } else if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = long
                .split_once('=')
                .map_or((long, None), |(n, v)| (n, Some(v)));
            if name.is_empty() {
                continue;
            }
            if "in-place".starts_with(name) || "file".starts_with(name) {
                return true;
            }
            if "expression".starts_with(name) {
                has_option_script = true;
                match value.or_else(|| words.next().copied()) {
                    Some(script) => scripts.push(script),
                    None => return true,
                }
            } else if "line-length".starts_with(name) && value.is_none() {
                words.next();
            }
        } else {
            for (at, letter) in arg.char_indices().skip(1) {
                match letter {
                    'i' | 'I' | 'f' => return true,
                    'e' => {
                        has_option_script = true;
                        let attached = &arg[at + 1..];
                        match attached {
                            "" => match words.next() {
                                Some(script) => scripts.push(script),
                                None => return true,
                            },
                            script => scripts.push(script),
                        }
                        break;
                    }
                    'l' => {
                        if at + 1 == arg.len() {
                            words.next();
                        }
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    sed_script_acts(&scripts.join("\n"))
}

/// Whether a script of `sed` has a command that writes (`w`, `W`, the flag `w` of `s`) or runs a
/// program (`e`, the flag `e` of `s`). A command that is not known counts as one.
fn sed_script_acts(script: &str) -> bool {
    let chars: Vec<char> = script.chars().collect();
    let n = chars.len();
    let mut i = 0;
    // Skips to the end of what stands between two delimiters, escapes included.
    let skip_part = |i: &mut usize, delimiter: char, brackets: bool| -> bool {
        while *i < n {
            match chars[*i] {
                '\\' => *i += 2,
                '[' if brackets => match skip_bracket(&chars, *i + 1, delimiter) {
                    Some(after) => *i = after,
                    None => return false,
                },
                c if c == delimiter => {
                    *i += 1;
                    return true;
                }
                _ => *i += 1,
            }
        }
        false
    };
    loop {
        while i < n && (chars[i].is_whitespace() || chars[i] == ';') {
            i += 1;
        }
        if i >= n {
            return false;
        }
        // The address.
        loop {
            match chars.get(i) {
                Some('0'..='9' | '$' | ',' | '~' | '+' | '!' | ' ') => i += 1,
                Some(&start @ ('/' | '\\')) => {
                    i += 1;
                    let mut delimiter = start;
                    if start == '\\' {
                        match chars.get(i) {
                            Some(&d) => delimiter = d,
                            None => return true,
                        }
                        i += 1;
                    }
                    if !skip_part(&mut i, delimiter, true) {
                        return true;
                    }
                    while matches!(chars.get(i), Some('I' | 'M')) {
                        i += 1;
                    }
                }
                _ => break,
            }
        }
        let Some(&command) = chars.get(i) else {
            return true;
        };
        i += 1;
        match command {
            '{' | '}' | '=' | 'd' | 'D' | 'g' | 'G' | 'h' | 'H' | 'n' | 'N' | 'p' | 'P' | 'x'
            | 'z' | 'F' => {}
            '#' | 'a' | 'i' | 'c' | 'r' | 'R' => {
                // To the end of the line; a backslash before the end goes on to the next.
                while i < n && chars[i] != '\n' {
                    i += if chars[i] == '\\' { 2 } else { 1 };
                }
            }
            'l' | 'L' | 'q' | 'Q' => {
                while chars
                    .get(i)
                    .is_some_and(|c| *c == ' ' || c.is_ascii_digit())
                {
                    i += 1;
                }
            }
            'b' | 't' | 'T' | ':' => {
                while i < n && chars[i] != ';' && chars[i] != '\n' {
                    i += 1;
                }
            }
            'y' | 's' => {
                let Some(&delimiter) = chars.get(i) else {
                    return true;
                };
                i += 1;
                if !skip_part(&mut i, delimiter, command == 's')
                    || !skip_part(&mut i, delimiter, false)
                {
                    return true;
                }
                if command == 's' {
                    while let Some(&flag) = chars.get(i) {
                        match flag {
                            'g' | 'p' | 'i' | 'I' | 'm' | 'M' | '0'..='9' => i += 1,
                            'e' | 'w' => return true,
                            _ => break,
                        }
                    }
                }
                if chars
                    .get(i)
                    .is_some_and(|c| !c.is_whitespace() && !";}#".contains(*c))
                {
                    return true;
                }
            }
            _ => return true,
        }
    }
}

/// Whether `awk` has an option other than the ones that only set a value, or a program that
/// writes (`print > f`), pipes (`| cmd`, `cmd | getline`), runs (`system`) or loads something.
fn awk_acts(rest: &[&str]) -> bool {
    let mut program: Option<&str> = None;
    let mut ended = false;
    let mut words = rest.iter();
    while let Some(&arg) = words.next() {
        if ended || arg == "-" || !arg.starts_with('-') {
            if program.is_none() {
                program = Some(arg);
            }
            // The words after the program are files and assignments.
            break;
        }
        if arg == "--" {
            ended = true;
        } else if arg == "-F" || arg == "-v" {
            words.next();
        } else if arg.starts_with("-F") || arg.starts_with("-v") {
            // The value is part of the word.
        } else if let Some(long) = arg.strip_prefix("--") {
            let name = long.split('=').next().unwrap_or_default();
            let takes_value = !name.is_empty()
                && ["field-separator", "assign"]
                    .iter()
                    .any(|full| full.starts_with(name));
            if !takes_value {
                return true;
            }
            if !long.contains('=') {
                words.next();
            }
        } else {
            return true;
        }
    }
    program.is_none_or(awk_program_acts)
}

fn awk_program_acts(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    // The program without its strings, regular expressions and comments.
    let mut code = String::new();
    let mut last = ' ';
    let mut i = 0;
    while i < n {
        let c = chars[i];
        match c {
            '"' | '/' if c == '"' || !(last.is_alphanumeric() || "_)]\"+-".contains(last)) => {
                i += 1;
                loop {
                    match chars.get(i) {
                        None | Some('\n') => return true,
                        Some('\\') => i += 2,
                        Some('[') if c == '/' => match skip_bracket(&chars, i + 1, '/') {
                            Some(after) => i = after,
                            None => return true,
                        },
                        Some(&end) if end == c => {
                            i += 1;
                            break;
                        }
                        Some(_) => i += 1,
                    }
                }
                code.push(c);
                code.push(c);
                last = if c == '"' { '"' } else { 'a' };
            }
            '/' => {
                // A division. When a quote stands before the next `/` on the line, the text may
                // be a regular expression after all, and the quotes would pair up wrongly.
                let rest = &chars[i + 1..];
                let line = rest.iter().take_while(|d| **d != '\n');
                if line.clone().any(|d| *d == '/')
                    && line.take_while(|d| **d != '/').any(|d| *d == '"')
                {
                    return true;
                }
                code.push(c);
                last = c;
                i += 1;
            }
            '#' => {
                while i < n && chars[i] != '\n' {
                    i += 1;
                }
            }
            _ => {
                code.push(c);
                if !c.is_whitespace() {
                    last = c;
                }
                i += 1;
            }
        }
    }
    if code.contains("system") || code.contains('@') || has_a_pipe(&code) {
        return true;
    }
    // A `>` of a `print` or `printf` that stands outside brackets is a redirection.
    let code: Vec<char> = code.chars().collect();
    let mut at = 0;
    while at < code.len() {
        if !code[at].is_alphanumeric() && code[at] != '_' {
            at += 1;
            continue;
        }
        let start = at;
        while at < code.len() && (code[at].is_alphanumeric() || code[at] == '_') {
            at += 1;
        }
        let word: String = code[start..at].iter().collect();
        if word == "print" || word == "printf" {
            let mut depth = 0_i32;
            for c in &code[at..] {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ';' | '\n' | '}' if depth <= 0 => break,
                    '>' if depth <= 0 => return true,
                    _ => {}
                }
            }
        }
    }
    false
}

/// A `|` that is not part of `||`.
fn has_a_pipe(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    chars.iter().enumerate().any(|(at, c)| {
        *c == '|' && (at == 0 || chars[at - 1] != '|') && chars.get(at + 1) != Some(&'|')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acts_of(program: &str, args: &[&str]) -> bool {
        acts(program, args, &[]).is_some()
    }

    #[test]
    fn e28_t04_c3_an_option_that_writes_or_runs_is_found() {
        for (program, args) in [
            ("sort", vec!["-o", "f", "a"]),
            ("sort", vec!["-ro", "f", "a"]),
            ("sort", vec!["a", "--output=f"]),
            ("sort", vec!["--out", "f", "a"]),
            ("sort", vec!["--compress-program=sh", "a"]),
            ("uniq", vec!["a", "b"]),
            ("uniq", vec!["-c", "a", "b"]),
            ("tree", vec!["-o", "f"]),
            ("tree", vec!["-a", "-R", "-H", "."]),
            ("rg", vec!["--pre", "sh", "x"]),
            ("rg", vec!["--pre=sh", "x"]),
            ("rg", vec!["--hostname-bin=sh", "x"]),
            ("file", vec!["-C", "-m", "magic"]),
            ("date", vec!["-s", "x"]),
            ("find", vec![".", "-fprintf", "f", "x"]),
            ("find", vec![".", "-fls", "f"]),
            ("find", vec![".", "-fprint0", "f"]),
            ("find", vec![".", "-okdir", "sh", ";"]),
            ("find", vec![".", "-exec", "sh", ";"]),
        ] {
            assert!(acts_of(program, &args), "{program} {args:?}");
        }
    }

    #[test]
    fn e28_t04_c3_a_use_that_only_reads_passes() {
        for (program, args) in [
            ("sort", vec!["a"]),
            ("sort", vec!["-u", "-k2,2", "-t,", "a"]),
            ("sort", vec!["-n", "-r"]),
            ("uniq", vec!["-c"]),
            ("uniq", vec!["-f", "1", "a"]),
            ("uniq", vec!["-f1", "a"]),
            ("uniq", vec!["-cf", "1", "a"]),
            ("uniq", vec!["--skip-fields", "1", "a"]),
            ("uniq", vec!["a"]),
            ("tree", vec!["-L", "2", "-a"]),
            ("rg", vec!["-n", "--pre-glob", "x", "y"]),
            ("rg", vec!["--files", "-g", "*.md"]),
            ("file", vec!["-b", "a"]),
            ("date", vec!["+%s"]),
            ("find", vec![".", "-name", "x", "-type", "f"]),
            ("ls", vec!["-la"]),
            ("grep", vec!["-rn", "x", "."]),
        ] {
            assert!(!acts_of(program, &args), "{program} {args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_a_sed_that_writes_or_runs_is_found() {
        for args in [
            vec!["-n", "w f", "a"],
            vec!["-n", "p;w f", "a"],
            vec!["-n", "/x/w f", "a"],
            vec!["s/a/b/w f", "a"],
            vec!["s/a/b/gw f", "a"],
            vec!["s/a/b/e", "a"],
            vec!["e echo", "a"],
            vec!["1e id", "a"],
            vec!["-e", "p", "-e", "W f", "a"],
            vec!["-ne", "w f", "a"],
            vec!["-ew f", "a"],
            vec!["--expression=w f", "a"],
            vec!["--expression", "w f", "a"],
            vec!["-i", "s/a/b/", "a"],
            vec!["-ni", "p", "a"],
            vec!["--in-place", "s/a/b/", "a"],
            vec!["-f", "script.sed", "a"],
            vec!["--file=script.sed", "a"],
            vec!["k", "a"],
            vec!["s/a/b", "a"],
        ] {
            assert!(sed_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_a_sed_that_only_reads_passes() {
        for args in [
            vec!["-n", "1,5p", "f"],
            vec!["s/a/b/g", "f"],
            vec!["s/web/wide/", "f"],
            vec!["-n", "/error/p", "f"],
            vec!["-n", "$p", "f"],
            vec!["-E", "s/(a|b)+/x/g;s/ +$//", "f"],
            vec!["-n", "/a/,/b/{p}", "f"],
            vec!["-e", "s/a/b/", "-e", "/x/d", "f"],
            vec![":a;N;$!ba;s/\\n/ /g", "f"],
            vec!["-n", "/a/I{p;q}", "f"],
            vec!["s|a/b|c|", "f"],
            vec!["y/abc/xyz/", "f"],
            vec!["5q", "f"],
            vec!["2,4d", "f"],
            vec!["-s", "-n", "$=", "f", "g"],
            vec!["-e", "a\\", "-e", "web", "f"],
        ] {
            assert!(!sed_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_an_awk_that_writes_or_runs_is_found() {
        for args in [
            vec!["BEGIN{print 1 > \"f\"}"],
            vec!["BEGIN{print 1 >> \"f\"}"],
            vec!["BEGIN{printf \"x\" > \"f\"}"],
            vec!["{print $1, $2 > $3}"],
            vec!["BEGIN{print(1) > \"f\"}"],
            vec!["BEGIN{print 1 | \"sh\"}"],
            vec!["BEGIN{\"id\" | getline x}"],
            vec!["BEGIN{system(\"id\")}"],
            vec!["BEGIN{print 1 |& \"sh\"}"],
            vec!["@load \"x\"; BEGIN{}"],
            vec!["-f", "prog.awk", "a"],
            vec!["--dump-variables=f", "{print}", "a"],
            vec!["-e", "BEGIN{}", "a"],
            vec!["BEGIN{i++ / 2; print 1 > \"f\"; j++ / 3}"],
            vec!["BEGIN{x = \"a"],
        ] {
            assert!(awk_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_an_awk_that_only_reads_passes() {
        for args in [
            vec!["{print $1}", "f"],
            vec!["-F:", "{print $1}", "f"],
            vec!["-F", ":", "{print $1}", "f"],
            vec!["-v", "x=1", "{print $1, x}", "f"],
            vec!["$1 > 5", "f"],
            vec!["$1 > 5 {print $2}", "f"],
            vec!["/a|b/ {print}", "f"],
            vec!["{print (a > b)}", "f"],
            vec!["{print \">\"; print \"a|b\"}", "f"],
            vec!["NR > 1 && ($2 || $3) {n++} END{print n}", "f"],
            vec!["{s += $1} END {print s / NR}", "f"],
            vec!["{ print $1 } # a > b", "f"],
            vec!["BEGIN{printf \"%s\\n\", \"x\"}"],
            vec!["{print}", "f", "x=1"],
        ] {
            assert!(!awk_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_an_awk_quote_after_a_division_or_inside_brackets_is_asked() {
        for args in [
            vec!["BEGIN{print /\"/ > \"f\"; x = /\"/}"],
            vec!["$0 ~ /[/\"]/ {print > \"f\"} /[/\"]/"],
            vec!["/[/a]/ {print > \"f\"}"],
            // `\]` is a letter for awk, so the bracket is still open at the `/`.
            vec!["/[\\]/\"]/ {print > \"f\"} /[\\]/\"]/"],
        ] {
            assert!(awk_acts(&args), "{args:?}");
        }
        for args in [
            vec!["/[0-9]+/", "f"],
            vec!["{print $1/$2}", "f"],
            vec!["{print a/b, \"x\"}", "f"],
            vec!["/[^]]x/ {print}", "f"],
            vec!["/[[:space:]]x/ {print}", "f"],
        ] {
            assert!(!awk_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c4_a_sed_delimiter_inside_brackets_is_asked() {
        for args in [vec!["/[/a]/w f", "a"], vec!["s/[/]/x/;w f", "a"]] {
            assert!(sed_acts(&args), "{args:?}");
        }
        for args in [
            vec!["-n", "/[[:space:]]x/p", "f"],
            vec!["s/[^]]*//", "f"],
            vec!["s/[a-z]/x/g", "f"],
            vec!["/[0-9]/d", "f"],
        ] {
            assert!(!sed_acts(&args), "{args:?}");
        }
    }

    #[test]
    fn e28_t04_c3_a_variable_that_changes_the_program_is_found() {
        let env = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert!(acts("rg", &["x"], &env(&["RIPGREP_CONFIG_PATH"])).is_some());
        assert!(acts("ls", &[], &env(&["PATH"])).is_some());
        assert!(acts("sort", &["a"], &env(&["LC_ALL", "LANG"])).is_none());
    }
}
