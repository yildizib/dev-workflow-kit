//! The reader of `.devflow/config.yml`, as the product document (section 13) describes it.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::path::{Component, Path};

use super::terms::ReadError;
use super::yaml::{self, Entry, Section, Value};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    /// Prepares a fresh copy of the project, for example by installing its dependencies.
    pub setup: Option<String>,
    /// The command that prints the version of the project; `None` when the project names none.
    pub version: Option<String>,
    /// The command that raises the version of the project to the number in the place of
    /// `{version}`; `None` when the developer raises it.
    pub raise_version: Option<String>,
    /// The command of each check that is named. It can be empty: the project has still to fill it in.
    pub commands: BTreeMap<Check, String>,
    /// Checks that do not exist in this project, with the reason.
    pub not_applicable: BTreeMap<Check, String>,
    /// The first stage in which a check runs, for the checks that the project moves.
    pub when: BTreeMap<Check, Stage>,
    /// Paths that a cleanup may delete.
    pub temporary: Vec<String>,
    pub generated: Vec<String>,
    /// The trackers the plan is carried to; none means local only.
    pub trackers: Vec<Tracker>,
    pub values: Values,
    /// The compiled files that a release ships; `None` when the project ships none.
    pub package: Option<Package>,
    /// The programs that the agent runs without a question, each as a command that is matched
    /// by its words; only the developer changes the list.
    pub run: Vec<String>,
}

/// What `results:` said before: the reports that devflow read. Nothing takes it in, and the
/// message says what does.
const GONE_RESULTS: &str = "'results' is not read any more: the command of a check writes the \
    lines `passed <test>`, `failed <test>` or `skipped <test>` itself, and the command of \
    `coverage` gets `{threshold}` and `{changed_files}`; take 'results' out";

/// Where the command takes the threshold, in percent of the lines.
pub const THRESHOLD: &str = "{threshold}";
/// Where the command takes the files that the work changed, each as one word of the shell.
pub const CHANGED_FILES: &str = "{changed_files}";

/// Where the command that raises the version takes the number.
pub const NUMBER: &str = "{version}";

/// The targets that a package can be built for.
pub const TARGETS: [&str; 2] = ["macos_arm64", "linux_x64"];

/// How the compiled files of a release are made: the same files for every target, and the
/// command that builds them there.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Package {
    /// The first part of the name of a package file.
    pub name: String,
    /// Where the build leaves the compiled files, from the root of the project.
    pub files: Vec<String>,
    /// The build command of each target.
    pub targets: BTreeMap<String, String>,
}

impl Package {
    /// What is not described yet, so that no package could be built.
    pub fn missing(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if self.name.is_empty() {
            missing.push("name");
        }
        if self.files.is_empty() {
            missing.push("files");
        }
        if self.targets.is_empty() {
            missing.push("a target (macos_arm64 or linux_x64) with its build command");
        }
        missing
    }
}

/// Where issues and pull requests are kept besides the local files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tracker {
    Github,
}

/// What a project may change, inside its limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Values {
    /// In percent of the lines.
    pub coverage_threshold: u32,
    pub task_review_required: bool,
    pub longest_epic_days: u32,
    pub parallel_tasks: u32,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            coverage_threshold: 80,
            task_review_required: false,
            longest_epic_days: 14,
            parallel_tasks: 1,
        }
    }
}

/// The stages a check can run in, in order. A check runs in its first stage and in every later one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    Commit,
    Task,
    Epic,
}

impl Stage {
    pub const ALL: [Self; 3] = [Self::Commit, Self::Task, Self::Epic];

    /// The name in the configuration.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Commit => "commit",
            Self::Task => "task",
            Self::Epic => "epic",
        }
    }
}

/// A check that the project brings the command for. The order is the one they run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    Format,
    Lint,
    UnusedImports,
    Compile,
    Build,
    Tests,
    Architecture,
    Functional,
    Screen,
    EndToEnd,
    Coverage,
    DependencyScan,
}

impl Check {
    pub const ALL: [Self; 12] = [
        Self::Format,
        Self::Lint,
        Self::UnusedImports,
        Self::Compile,
        Self::Build,
        Self::Tests,
        Self::Architecture,
        Self::Functional,
        Self::Screen,
        Self::EndToEnd,
        Self::Coverage,
        Self::DependencyScan,
    ];

    /// The name in the configuration.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::Lint => "lint",
            Self::UnusedImports => "unused_imports",
            Self::Compile => "compile",
            Self::Build => "build",
            Self::Tests => "tests",
            Self::Architecture => "architecture",
            Self::Functional => "functional",
            Self::Screen => "screen",
            Self::EndToEnd => "end_to_end",
            Self::Coverage => "coverage",
            Self::DependencyScan => "dependency_scan",
        }
    }
}

type Problem = (usize, String);

/// Reads the text of a `config.yml`. `file` is only named in the error.
pub fn read(file: &str, text: &str) -> Result<Config, ReadError> {
    yaml::read(text)
        .and_then(config)
        .map_err(|(line, message)| ReadError {
            file: file.to_owned(),
            line,
            message,
        })
}

/// Whether every place of the files stands alone. Inside quotes or beside other text the files
/// would not be one word each.
fn is_alone(template: &str) -> bool {
    let is_edge = |c: Option<char>| c.is_none_or(char::is_whitespace);
    template.match_indices(CHANGED_FILES).all(|(at, place)| {
        is_edge(template[..at].chars().next_back())
            && is_edge(template[at + place.len()..].chars().next())
    })
}

fn config(sections: Vec<Section>) -> Result<Config, Problem> {
    let mut config = Config::default();
    for section in sections {
        match section.key.as_str() {
            "setup" => {
                config.setup = match section.value {
                    Value::Empty => None,
                    Value::Plain(command) => Some(command),
                    _ => return Err((section.line, "'setup' takes one command".to_owned())),
                }
            }
            "version" => {
                config.version = match section.value {
                    Value::Plain(command) => Some(command),
                    _ => {
                        let message = "'version' takes the one command that prints the version";
                        return Err((section.line, message.to_owned()));
                    }
                }
            }
            "raise_version" => {
                config.raise_version = match section.value {
                    Value::Plain(command) if command.contains(NUMBER) => Some(command),
                    _ => {
                        let message = format!(
                            "'raise_version' takes the one command that raises the version, with \
                             {NUMBER} in the place of the number"
                        );
                        return Err((section.line, message));
                    }
                }
            }
            "checks" => {
                for entry in entries(section)? {
                    let check = check(&entry)?;
                    if config.not_applicable.contains_key(&check) {
                        return Err(contradiction(&entry));
                    }
                    if check == Check::Coverage && !is_alone(&entry.value) {
                        let message = format!(
                            "{CHANGED_FILES} stands alone, with a space on each side and without \
                             quotes: each file is one word already"
                        );
                        return Err((entry.line, message));
                    }
                    config.commands.insert(check, entry.value);
                }
            }
            "not_applicable" => {
                for entry in entries(section)? {
                    let check = check(&entry)?;
                    if entry.value.is_empty() {
                        let message = format!("'{}' is not applicable without a reason", entry.key);
                        return Err((entry.line, message));
                    }
                    if config.commands.contains_key(&check) {
                        return Err(contradiction(&entry));
                    }
                    config.not_applicable.insert(check, entry.value);
                }
            }
            "when" => {
                for entry in entries(section)? {
                    let check = check(&entry)?;
                    let stage = stage(&entry)?;
                    if check == Check::Tests && stage > Stage::Task {
                        let message =
                            "'tests' runs at the end of a task at the latest, because it \
                                       proves the criteria of the task; use commit or task"
                                .to_owned();
                        return Err((entry.line, message));
                    }
                    config.when.insert(check, stage);
                }
            }
            "results" => return Err((section.line, GONE_RESULTS.to_owned())),
            "temporary" => config.temporary = paths(section)?,
            "generated" => config.generated = paths(section)?,
            "trackers" => config.trackers = trackers(section)?,
            "package" => config.package = Some(package(section)?),
            "run" => config.run = commands(section)?,
            "values" => {
                for entry in entries(section)? {
                    set_value(&mut config.values, &entry)?;
                }
            }
            key => {
                let message = format!(
                    "unknown key '{key}'; known are: setup, checks, not_applicable, \
                     temporary, generated, trackers, values, package, version, raise_version, when, run"
                );
                return Err((section.line, message));
            }
        }
    }
    Ok(config)
}

/// `name`, `files` (paths, separated by commas) and one build command for each target.
fn package(section: Section) -> Result<Package, Problem> {
    let mut package = Package::default();
    for entry in entries(section)? {
        match entry.key.as_str() {
            "name" => {
                let plain = entry
                    .value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
                if entry.value.is_empty() || !plain {
                    let message = format!(
                        "'name' is letters, digits, '-', '_' or '.', not '{}'",
                        entry.value
                    );
                    return Err((entry.line, message));
                }
                package.name = entry.value;
            }
            "files" => {
                for file in entry
                    .value
                    .split(',')
                    .map(str::trim)
                    .filter(|file| !file.is_empty())
                {
                    package.files.push(path(entry.line, file.to_owned())?);
                }
            }
            target if TARGETS.contains(&target) => {
                if entry.value.is_empty() {
                    let message = format!("'{target}' needs the command that builds it");
                    return Err((entry.line, message));
                }
                package.targets.insert(target.to_owned(), entry.value);
            }
            _ => {
                let known = format!("name, files, {}", TARGETS.join(", "));
                return Err(unknown(&entry, &known));
            }
        }
    }
    Ok(package)
}

fn entries(section: Section) -> Result<Vec<Entry>, Problem> {
    match section.value {
        Value::Empty => Ok(Vec::new()),
        Value::Map(entries) => Ok(entries),
        _ => {
            let message = format!("'{}' takes 'key: value' lines below it", section.key);
            Err((section.line, message))
        }
    }
}

fn check(entry: &Entry) -> Result<Check, Problem> {
    Check::ALL
        .into_iter()
        .find(|check| check.name() == entry.key)
        .ok_or_else(|| unknown(entry, &Check::ALL.map(Check::name).join(", ")))
}

fn stage(entry: &Entry) -> Result<Stage, Problem> {
    Stage::ALL
        .into_iter()
        .find(|stage| stage.name() == entry.value)
        .ok_or_else(|| {
            let known = Stage::ALL.map(Stage::name).join(", ");
            let message = format!("unknown stage '{}'; known are: {known}", entry.value);
            (entry.line, message)
        })
}

fn contradiction(entry: &Entry) -> Problem {
    let message = format!("'{}' is in 'checks' and in 'not_applicable'", entry.key);
    (entry.line, message)
}

fn unknown(entry: &Entry, known: &str) -> Problem {
    let message = format!("unknown key '{}'; known are: {known}", entry.key);
    (entry.line, message)
}

fn paths(section: Section) -> Result<Vec<String>, Problem> {
    match section.value {
        Value::Empty => Ok(Vec::new()),
        Value::List(items) => items
            .into_iter()
            .map(|item| path(item.line, item.value))
            .collect(),
        _ => {
            let message = format!("'{}' takes a list of paths below it", section.key);
            Err((section.line, message))
        }
    }
}

/// The commands below `run:`, each one a program and its words, nothing that a shell would read.
fn commands(section: Section) -> Result<Vec<String>, Problem> {
    match section.value {
        Value::Empty => Ok(Vec::new()),
        Value::List(items) => items
            .into_iter()
            .map(|item| command(item.line, item.value))
            .collect(),
        _ => {
            let message = "'run' takes a list of commands below it".to_owned();
            Err((section.line, message))
        }
    }
}

/// An entry is refused as it stands, never cut down to a good one.
fn command(line: usize, entry: String) -> Result<String, Problem> {
    let refuse = |what: &str| {
        let message = format!(
            "'{}' in 'run' has {what}; an entry is a program and its words, as plain text",
            entry.escape_debug()
        );
        Err((line, message))
    };
    let sign = |c: char| match c {
        ';' | '&' | '|' | '$' | '<' | '>' => Some(format!("'{c}'")),
        '`' => Some("a backtick".to_owned()),
        '(' | ')' | '[' | ']' => Some("a bracket".to_owned()),
        '{' | '}' => Some("a brace".to_owned()),
        '#' => Some("a comment sign".to_owned()),
        '\n' | '\r' => Some("a line break".to_owned()),
        _ => None,
    };
    if let Some(what) = entry.chars().find_map(sign) {
        return refuse(&what);
    }
    let Some(first) = entry.split_whitespace().next() else {
        return refuse("no words");
    };
    if let Some((name, _)) = first.split_once('=') {
        let is_name = name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if is_name {
            return refuse("a variable in front");
        }
    }
    Ok(entry)
}

/// `trackers: github`, or a list of names below the key.
fn trackers(section: Section) -> Result<Vec<Tracker>, Problem> {
    let tracker = |line: usize, name: &str| match name {
        "github" => Ok(Tracker::Github),
        other => Err((line, format!("unknown tracker '{other}'; known is: github"))),
    };
    match section.value {
        Value::Empty => Ok(Vec::new()),
        Value::Plain(name) => Ok(vec![tracker(section.line, &name)?]),
        Value::List(items) => items
            .iter()
            .map(|item| tracker(item.line, &item.value))
            .collect(),
        Value::Map(_) => {
            let message = "'trackers' takes a name, or a list of names below it".to_owned();
            Err((section.line, message))
        }
    }
}

/// Only a path below the root: a cleanup must never reach outside the project or delete all of it.
fn path(line: usize, path: String) -> Result<String, Problem> {
    let mut below = false;
    for component in Path::new(&path).components() {
        match component {
            Component::Normal(_) => below = true,
            Component::CurDir => {}
            _ => {
                below = false;
                break;
            }
        }
    }
    if below {
        Ok(path)
    } else {
        let message = format!("'{path}' is not a path inside the project");
        Err((line, message))
    }
}

fn set_value(values: &mut Values, entry: &Entry) -> Result<(), Problem> {
    match entry.key.as_str() {
        "coverage_threshold" => values.coverage_threshold = number(entry, 80..=100)?,
        "longest_epic_days" => values.longest_epic_days = number(entry, 1..=14)?,
        "parallel_tasks" => values.parallel_tasks = number(entry, 1..=u32::MAX)?,
        "task_review" => {
            values.task_review_required = match entry.value.as_str() {
                "required" => true,
                "optional" => false,
                other => {
                    let message = format!("'task_review' is required or optional, not '{other}'");
                    return Err((entry.line, message));
                }
            }
        }
        _ => {
            let known = "coverage_threshold, task_review, longest_epic_days, parallel_tasks";
            return Err(unknown(entry, known));
        }
    }
    Ok(())
}

fn number(entry: &Entry, allowed: RangeInclusive<u32>) -> Result<u32, Problem> {
    entry
        .value
        .parse()
        .ok()
        .filter(|number| allowed.contains(number))
        .ok_or_else(|| {
            let Entry { line, key, value } = entry;
            let message = if *allowed.end() == u32::MAX {
                format!(
                    "'{key}' is a number from {}, not '{value}'",
                    allowed.start()
                )
            } else {
                let (start, end) = allowed.into_inner();
                format!("'{key}' is a number from {start} to {end}, not '{value}'")
            };
            (*line, message)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "\
setup: npm ci
checks:
  tests: npm test
  lint: npx eslint . --max-warnings 0
  build:
not_applicable:
  screen: there are no screens
temporary:
  - tmp/
  - ./out put
generated:
  - src/generated
values:
  coverage_threshold: 90
  task_review: required
  longest_epic_days: 7
  parallel_tasks: 2
";

    #[test]
    fn e09_t04_c1_a_package_has_a_name_files_and_a_build_command_for_each_target() {
        let text = "package:\n  name: tool\n  files: bin/tool, bin/other\n  macos_arm64: make mac\n  linux_x64: make linux\n";
        let package = read("config.yml", text).unwrap().package.unwrap();
        assert_eq!(package.name, "tool");
        assert_eq!(package.files, ["bin/tool", "bin/other"]);
        assert_eq!(package.targets["linux_x64"], "make linux");
        assert!(package.missing().is_empty());
        assert!(read("config.yml", "checks:\n").unwrap().package.is_none());
        let half = read("config.yml", "package:\n  name: tool\n")
            .unwrap()
            .package
            .unwrap();
        assert_eq!(half.missing().len(), 2);
    }

    #[test]
    fn e09_t04_c1_a_package_description_that_is_not_understood_is_refused() {
        let wrong = [
            ("package:\n  windows: make\n", "unknown key 'windows'"),
            ("package:\n  macos_arm64:\n", "needs the command"),
            ("package:\n  name: a b\n", "'name' is letters"),
            ("package:\n  files: ../outside\n", "not a path inside"),
        ];
        for (text, said) in wrong {
            assert!(refused(text).contains(said), "{text}: {}", refused(text));
        }
    }

    #[test]
    fn e21_t01_c1_the_command_of_the_version_is_read_and_a_wrong_one_is_refused() {
        let config = read("config.yml", "version: sh version.sh\n").unwrap();
        assert_eq!(config.version.as_deref(), Some("sh version.sh"));
        assert_eq!(read("config.yml", "checks:\n").unwrap().version, None);
        for text in [
            "version:\n",
            "version:\n  second: line\n",
            "version:\n  - a\n",
        ] {
            let said = refused(text);
            assert!(
                said.contains("'version' takes the one command"),
                "{text}: {said}"
            );
            assert!(said.contains(":1"), "{text}: {said}");
        }
    }

    #[test]
    fn e26_t04_c1_the_command_that_raises_the_version_is_read_and_names_the_number() {
        let config = read("config.yml", "raise_version: sh raise.sh {version}\n").unwrap();
        assert_eq!(
            config.raise_version.as_deref(),
            Some("sh raise.sh {version}")
        );
        assert_eq!(read("config.yml", "checks:\n").unwrap().raise_version, None);
        for wrong in ["", " sh raise.sh", " sh raise.sh {Version}", "\n  - a"] {
            let said = refused(&format!("setup: make\nraise_version:{wrong}\n"));
            assert!(said.contains("{version}"), "{wrong}: {said}");
            assert!(said.contains(":2"), "{wrong}: {said}");
        }
    }

    #[test]
    fn e27_t03_c1_run_is_read_as_a_list_of_commands_and_a_project_without_it_has_none() {
        let text = "run:\n  - git status\n  - cargo test --lib\n  - ls\nchecks:\n";
        let config = read("config.yml", text).unwrap();
        assert_eq!(config.run, ["git status", "cargo test --lib", "ls"]);
        for without in ["checks:\n", "run:\nchecks:\n", "run:\n  # only a comment\n"] {
            assert_eq!(
                read("config.yml", without).unwrap().run,
                Vec::<String>::new()
            );
        }
        for wrong in ["run: git status\n", "run:\n  a: b\n"] {
            let said = refused(wrong);
            assert!(said.contains("'run' takes a list of commands"), "{said}");
        }
        assert!(refused("run:\n  - ls\nrun:\n  - pwd\n").contains(":3:"));
    }

    #[test]
    fn e27_t03_c2_an_entry_that_is_more_than_a_program_and_its_words_is_refused_with_its_line() {
        let cases = [
            "git status; ls",
            "git status & ls",
            "git status && ls",
            "git log | head",
            "echo $HOME",
            "echo a$(ls)",
            "echo `ls`",
            "echo a`ls`",
            "ls (a)",
            "ls a)",
            "ls [a]",
            "ls a]",
            "ls {a,b}",
            "ls a}",
            "cat < file",
            "ls a>b",
            "ls 2>&1",
            "ls a#b",
            "ls # all",
            "CI=1 cargo test",
            "A_1=x ls",
            "a=b",
            "\"git status\"",
            "'git status'",
            "[git status]",
            "{git status}",
            "- ",
        ];
        for entry in cases {
            let said = refused(&format!("run:\n  - ls\n  - {entry}\n"));
            assert!(said.contains("config.yml:3:"), "{entry}: {said}");
        }
    }

    #[test]
    fn e27_t03_c2_the_message_names_the_sign_and_a_line_break_or_no_words_is_refused() {
        for (entry, sign) in [
            ("git status; ls", "';'"),
            ("echo $HOME", "'$'"),
            ("ls [a]", "a bracket"),
            ("ls {a}", "a brace"),
            ("CI=1 ls", "a variable in front"),
        ] {
            let said = refused(&format!("run:\n  - {entry}\n"));
            assert!(said.contains(sign), "{entry}: {said}");
        }
        let item = |value: &str| Section {
            line: 1,
            key: "run".to_owned(),
            value: Value::List(vec![yaml::Item {
                line: 2,
                value: value.to_owned(),
            }]),
        };
        for value in ["a\nb", "a\rb", "", "   "] {
            let (line, message) = config(vec![item(value)]).unwrap_err();
            assert_eq!(line, 2, "{value:?}");
            assert!(message.contains("run"), "{value:?}: {message}");
        }
        assert!(config(vec![item("git status")]).is_ok());
    }

    fn refused(text: &str) -> String {
        read("config.yml", text).unwrap_err().to_string()
    }

    #[test]
    fn e02_t01_c1_everything_a_project_sets_is_read() {
        let config = read("config.yml", CONFIG).unwrap();
        assert_eq!(
            config,
            Config {
                setup: Some("npm ci".into()),
                version: None,
                raise_version: None,
                run: Vec::new(),
                commands: [
                    (Check::Lint, "npx eslint . --max-warnings 0".into()),
                    (Check::Build, String::new()),
                    (Check::Tests, "npm test".into()),
                ]
                .into(),
                not_applicable: [(Check::Screen, "there are no screens".into())].into(),
                temporary: vec!["tmp/".into(), "./out put".into()],
                generated: vec!["src/generated".into()],
                trackers: Vec::new(),
                values: Values {
                    coverage_threshold: 90,
                    task_review_required: true,
                    longest_epic_days: 7,
                    parallel_tasks: 2,
                },
                package: None,
                when: BTreeMap::new(),
            }
        );
    }

    #[test]
    fn e02_t01_c1_what_is_not_set_has_its_default() {
        for text in ["", "setup:\nchecks:\ntemporary:\nvalues:\n"] {
            let config = read("config.yml", text).unwrap();
            assert_eq!(config, Config::default());
            assert_eq!(config.values.coverage_threshold, 80);
            assert!(!config.values.task_review_required);
            assert_eq!(config.values.longest_epic_days, 14);
            assert_eq!(config.values.parallel_tasks, 1);
        }
    }

    #[test]
    fn e02_t01_c1_every_check_is_read_by_its_name() {
        for check in Check::ALL {
            let text = format!("checks:\n  {}: run", check.name());
            let config = read("config.yml", &text).unwrap();
            assert_eq!(config.commands, [(check, "run".to_owned())].into());
        }
    }

    #[test]
    fn e02_t01_c2_unknown_and_repeated_keys_are_refused_with_file_and_line() {
        for (text, expected) in [
            ("\nchekcs:", "config.yml:2: unknown key 'chekcs'"),
            ("checks:\n  test: a", "config.yml:2: unknown key 'test'"),
            ("not_applicable:\n  ui: a", "config.yml:2: unknown key 'ui'"),
            ("values:\n  speed: 1", "config.yml:2: unknown key 'speed'"),
            (
                "checks:\n  lint: a\n  lint: b",
                "config.yml:3: 'lint' is given twice",
            ),
            ("setup: \"a\"", "config.yml:1: the value"),
        ] {
            let message = refused(text);
            assert!(message.starts_with(expected), "{message}");
        }
    }

    #[test]
    fn e27_t05_c4_the_place_of_the_files_stands_alone() {
        for good in [
            "x",
            "x {changed_files}",
            "x {changed_files} y",
            "{changed_files}",
        ] {
            assert!(is_alone(good), "{good}");
        }
        for bad in [
            "x \"{changed_files}\"",
            "x '{changed_files}'",
            "sh -c 'x {changed_files}'",
            "x --files={changed_files}",
            "x {changed_files} \"{changed_files}\"",
        ] {
            assert!(!is_alone(bad), "{bad}");
        }
    }

    #[test]
    fn e27_t05_c4_a_place_of_the_files_in_quotes_is_refused_with_its_line() {
        let message = refused("checks:\n  lint: a\n  coverage: x \"{changed_files}\"");
        assert!(
            message.starts_with("config.yml:3: {changed_files} stands alone"),
            "{message}"
        );
        assert!(read("config.yml", "checks:\n  coverage: x {changed_files}").is_ok());
    }

    #[test]
    fn e27_t05_c3_a_configuration_with_results_is_refused_with_its_line_and_what_takes_its_place() {
        for text in [
            "results:\n  tests: a.xml",
            "checks:\n  lint: x\n\nresults:",
            "results:\n  coverage: lcov.info\n  tests: b.xml\n",
        ] {
            let message = refused(text);
            let line = text
                .lines()
                .position(|line| line == "results:")
                .unwrap_or(0)
                + 1;
            let start = format!("config.yml:{line}: 'results' is not read any more");
            assert!(message.starts_with(&start), "{message}");
            for word in ["passed <test>", "failed <test>", "skipped <test>"] {
                assert!(message.contains(word), "{message}");
            }
            assert!(message.contains("{threshold}"), "{message}");
            assert!(message.contains("{changed_files}"), "{message}");
        }
    }

    #[test]
    fn e02_t01_c3_a_threshold_under_80_is_refused() {
        for value in ["79", "0", "101", "-90", "80%", "eighty", ""] {
            let message = refused(&format!("values:\n  coverage_threshold: {value}"));
            let start = "config.yml:2: 'coverage_threshold' is a number from 80 to 100";
            assert!(message.starts_with(start), "{message}");
        }
    }

    #[test]
    fn e02_t01_c3_a_check_with_a_command_cannot_be_not_applicable() {
        for text in [
            "checks:\n  screen: a\nnot_applicable:\n  screen: b",
            "not_applicable:\n  screen: b\nchecks:\n  screen: a",
            "checks:\n  screen:\nnot_applicable:\n  screen: b",
        ] {
            assert_eq!(
                refused(text),
                "config.yml:4: 'screen' is in 'checks' and in 'not_applicable'"
            );
        }
    }

    #[test]
    fn e02_t01_c4_the_configuration_of_this_repository_is_read() {
        let text = include_str!("../../.devflow/config.yml");
        let config = read(".devflow/config.yml", text).unwrap();
        for check in Check::ALL {
            let command = config.commands.get(&check).is_some_and(|c| !c.is_empty());
            let left_out = config.not_applicable.contains_key(&check);
            assert!(command || left_out, "{}", check.name());
        }
    }

    #[test]
    fn a_path_outside_the_project_is_refused() {
        for path in ["/tmp", "../other", "a/../../b", ".", "./"] {
            let message = refused(&format!("temporary:\n  - {path}"));
            assert!(message.contains(":2: "), "{message}");
            assert!(message.contains("inside the project"), "{message}");
        }
    }

    #[test]
    fn a_wrong_kind_of_value_is_refused() {
        for (text, expected) in [
            ("setup:\n  - a", ":1: 'setup' takes one command"),
            ("checks: a", ":1: 'checks' takes 'key: value' lines"),
            ("temporary: a", ":1: 'temporary' takes a list"),
            (
                "not_applicable:\n  screen:",
                ":2: 'screen' is not applicable",
            ),
            (
                "values:\n  task_review: yes",
                ":2: 'task_review' is required",
            ),
            (
                "values:\n  longest_epic_days: 15",
                ":2: 'longest_epic_days'",
            ),
            (
                "values:\n  parallel_tasks: 0",
                ":2: 'parallel_tasks' is a number from 1,",
            ),
        ] {
            let message = refused(text);
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn e06_t01_c2_a_tracker_is_named_by_one_word_or_a_list_and_nothing_else() {
        let tracker = |text: &str| read("config.yml", text).map(|config| config.trackers);
        assert_eq!(tracker("trackers: github\n").unwrap(), [Tracker::Github]);
        assert_eq!(
            tracker("trackers:\n  - github\n").unwrap(),
            [Tracker::Github]
        );
        assert_eq!(tracker("trackers:\n").unwrap(), []);
        assert_eq!(tracker("checks:\n").unwrap(), []);
        assert!(refused("trackers: gitlab\n").contains("config.yml:1: unknown tracker 'gitlab'"));
        assert!(refused("trackers:\n  a: b\n").contains("takes a name, or a list"));
    }

    #[test]
    fn e27_t02_c1_when_names_the_first_stage_of_a_check() {
        let config = read(
            "config.yml",
            "when:\n  lint: epic\n  build: commit\n  tests: task\n",
        )
        .unwrap();
        assert_eq!(
            config.when,
            [
                (Check::Lint, Stage::Epic),
                (Check::Build, Stage::Commit),
                (Check::Tests, Stage::Task)
            ]
            .into()
        );
        assert!(read("config.yml", "checks:\n").unwrap().when.is_empty());
        assert!(read("config.yml", "when:\n").unwrap().when.is_empty());
    }

    #[test]
    fn e27_t02_c1_an_unknown_check_or_stage_is_refused_with_its_line() {
        let check = refused("setup: make\nwhen:\n  lnit: epic\n");
        assert!(
            check.starts_with("config.yml:3: unknown key 'lnit'"),
            "{check}"
        );
        let stage = refused("when:\n  lint: soon\n");
        assert!(stage.starts_with("config.yml:2: "), "{stage}");
        assert!(stage.contains("commit, task, epic"), "{stage}");
        let twice = refused("when:\n  lint: task\n  lint: epic\n");
        assert!(twice.starts_with("config.yml:3: "), "{twice}");
        assert!(refused("when: epic\n").starts_with("config.yml:1: "));
    }

    #[test]
    fn e27_t02_c3_tests_later_than_task_is_refused_with_its_line() {
        let said = refused("checks:\n  tests: make\nwhen:\n  lint: epic\n  tests: epic\n");
        assert!(said.starts_with("config.yml:5: "), "{said}");
        assert!(said.contains("tests"), "{said}");
    }
}
