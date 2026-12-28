//! Publish a built archive as the bot. Without `--publish` every check runs and the commands
//! are printed, none of them carried out.
use super::*;

const REPOSITORY: &str = "entaxis/entaxis";

/// How a place of the announcement starts that waits for the final build.
const OPEN: &str = "OPEN-";

/// The format of the entry that says a version may go out.
const ENTRY: &str = "release-entry/1";

/// The entry is for this program and version, says that it is planned, and names no open question.
/// Its owner writes it from its own records. A field that is missing stops the publication like a
/// wrong one: a release cannot be taken back. An entry without a program is one for `spec`.
fn entered(program: &Program, entry: Option<&str>) -> Result<()> {
    let entry: Value = serde_json::from_str(
        entry.ok_or("no entry of this publication: give --entry FILE, also without --publish")?,
    )?;
    let is = |key: &str, value: &str| match entry[key].as_str() {
        Some(text) if text == value => Ok(()),
        Some(text) => Err(format!("the entry has the {key} {text}, expected {value}")),
        None => Err(format!("the entry has no {key}")),
    };
    is("format", ENTRY)?;
    if program.key != "spec" || !entry["program"].is_null() {
        is("program", program.key)?;
    }
    is("version", program.version)?;
    is("state", "planned")?;
    let open = entry["open"]
        .as_array()
        .ok_or("the entry does not say which questions are open")?;
    if open.is_empty() {
        return Ok(());
    }
    let names: Vec<String> = open.iter().map(Value::to_string).collect();
    Err(format!("an open question holds this version: {}", names.join(", ")).into())
}

/// The bot's installation token and the program that answers git with it.
struct Bot {
    token: String,
    askpass: PathBuf,
}

fn bot(root: &Path) -> Result<Bot> {
    let dir = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("no XDG_RUNTIME_DIR")?)
        .join("entaxis-bot");
    let token = fs::read_to_string(dir.join("token"))?.trim().to_owned();
    require(
        token.starts_with("ghs_"),
        "no installation token of the bot",
    )?;
    let names = line(
        Command::new("git")
            .current_dir(root)
            .args(["log", "--format=%an%n%cn"]),
    )?;
    let user = line(
        Command::new("git")
            .current_dir(root)
            .args(["config", "user.name"]),
    )?;
    require(
        names
            .lines()
            .chain([user.as_str()])
            .all(|n| n == "entaxis-bot[bot]"),
        "this checkout or one of its commits is not the bot's",
    )?;
    let askpass = dir.join("askpass");
    Ok(Bot { token, askpass })
}

/// Tag the release commit, push it and create the release. The runtime keeps the mark "latest".
fn steps(program: &Program, root: &Path, archive: &Path, release: &Value) -> Vec<Command> {
    let tag = program.tag();
    let title = format!("{} {}", program.title, program.version);
    let text = |key: &str| release[key].as_str().unwrap_or_default().to_owned();
    let command = |program: &str, args: &[&str]| {
        let mut command = Command::new(program);
        command.current_dir(root).args(args);
        command
    };
    let message = format!(
        "{title}: {} {}, distribution {}",
        program.part,
        text(program.key),
        text("distribution")
    );
    let url = format!("https://github.com/{REPOSITORY}.git");
    let mut create = command("gh", &["release", "create", &tag]);
    create
        .arg(archive)
        .arg(format!("{}.sha256", archive.display()));
    create.args(["-R", REPOSITORY, "--verify-tag", "--latest=false"]);
    create.args(["--title", &title]);
    create.args(["--notes-file", &program.announcement()]);
    vec![
        command("git", &["tag", "-a", &tag, "-m", &message]),
        command(
            "git",
            &[
                "-c",
                "credential.helper=",
                "push",
                &url,
                "HEAD:main",
                &format!("refs/tags/{tag}"),
            ],
        ),
        create,
    ]
}

fn carry_out(steps: Vec<Command>, bot: Option<Bot>, config: &Path) -> Result<()> {
    for mut step in steps {
        println!("{step:?}");
        if let Some(bot) = &bot {
            step.env("GH_TOKEN", &bot.token)
                .env("GH_CONFIG_DIR", config)
                .env("GIT_ASKPASS", &bot.askpass)
                .env("GIT_TERMINAL_PROMPT", "0");
            execute(&mut step)?;
        }
    }
    if bot.is_none() {
        println!("Nothing was published. Add --publish to carry these commands out.");
    }
    Ok(())
}

/// The announcement leaves no place open and names the source and the digest of this archive.
fn announced(program: &Program, notes: &str, commit: &str, sum: &str) -> Result<()> {
    if let Some(place) = notes.split_whitespace().find(|word| word.contains(OPEN)) {
        return Err(format!("the announcement still has the open place {place}").into());
    }
    let part = program.part;
    require(
        valid_commit(commit) && notes.contains(&format!("{commit}  {part}\n")),
        &format!("the announcement does not name the {part} revision of this archive"),
    )?;
    require(
        notes.contains(sum),
        "the announcement does not hold the digest of this archive",
    )
}

pub(super) fn publish(
    program: &'static Program,
    root: &Path,
    output: &Path,
    entry: Option<&str>,
    carry: bool,
) -> Result<()> {
    entered(
        program,
        entry.map(fs::read_to_string).transpose()?.as_deref(),
    )?;
    revision(root)?;
    let name = program.archive();
    let archive = output.join(format!("{name}.tar.gz"));
    let sum = format!("{}  {name}.tar.gz\n", hex(&fs::read(&archive)?));
    require(
        fs::read_to_string(format!("{}.sha256", archive.display()))? == sum,
        "archive digest mismatch",
    )?;
    let unpacked = output.join("unpacked");
    if unpacked.exists() {
        fs::remove_dir_all(&unpacked)?;
    }
    fs::create_dir(&unpacked)?;
    execute(
        Command::new("tar")
            .current_dir(&unpacked)
            .arg("-xzf")
            .arg(&archive),
    )?;
    let release = verify::installed(&Unpacked {
        program,
        dir: &unpacked.join(name),
        near: output,
    })?;
    execute(Command::new("git").current_dir(root).args([
        "merge-base",
        "--is-ancestor",
        release["distribution"].as_str().unwrap_or_default(),
        "HEAD",
    ]))?;
    readme_current(program, &fs::read_to_string(root.join("README.md"))?)?;
    announced(
        program,
        &fs::read_to_string(root.join(program.announcement()))?,
        release[program.key].as_str().unwrap_or_default(),
        &sum,
    )?;
    let bot = if carry { Some(bot(root)?) } else { None };
    let steps = steps(program, root, &archive, &release);
    carry_out(steps, bot, &output.join(".gh"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(version: &str, state: &str, open: Value) -> String {
        json!({"format": ENTRY, "version": version, "state": state, "open": open}).to_string()
    }

    fn spec() -> &'static Program {
        programs::find("spec").unwrap()
    }

    fn entered(text: Option<&str>) -> Result<()> {
        super::entered(spec(), text)
    }

    #[test]
    fn an_entry_lets_out_the_program_it_names_and_no_other() {
        let ui = programs::find("spec-ui").unwrap();
        for (named, held) in [
            (Value::Null, [false, true]),
            (json!("spec"), [false, true]),
            (json!("spec-ui"), [true, false]),
        ] {
            let answers = [spec(), ui].map(|p| {
                let text = json!({"format": ENTRY, "version": p.version, "state": "planned", "open": [], "program": named});
                super::entered(p, Some(&text.to_string())).is_err()
            });
            assert_eq!(answers, held, "{named}");
        }
    }

    #[test]
    fn without_an_entry_nothing_is_published_and_no_command_is_printed() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        for carry in [false, true] {
            for program in &programs::PROGRAMS {
                let program = programs::find(program.key).unwrap();
                let publish = |entry| publish(program, dir, dir, entry, carry);
                let error = publish(None).unwrap_err().to_string();
                assert!(error.contains("--entry"), "{error}");
                assert!(publish(Some("no-such-entry")).is_err());
            }
        }
    }

    #[test]
    fn an_entry_whose_question_is_open_stops_the_publication() {
        let held = entry(spec().version, "planned", json!(["a-question"]));
        let error = entered(Some(&held)).unwrap_err().to_string();
        assert!(error.contains("a-question"), "{error}");
    }

    #[test]
    fn an_entry_whose_questions_are_closed_lets_this_version_go_out() {
        entered(Some(&entry(spec().version, "planned", json!([])))).unwrap();
        for (text, why) in [
            (entry("0.0.9", "planned", json!([])), "version 0.0.9"),
            (
                entry(spec().version, "published", json!([])),
                "state published",
            ),
            (
                entry(spec().version, "planned", Value::Null),
                "which questions",
            ),
            (
                json!({"version": spec().version, "state": "planned", "open": []}).to_string(),
                "no format",
            ),
        ] {
            let error = entered(Some(&text)).unwrap_err().to_string();
            assert!(error.contains(why), "{error}");
        }
        assert!(entered(Some("")).is_err());
    }

    #[test]
    fn an_open_place_or_another_build_stops_the_publication() {
        let (commit, digest) = ("a".repeat(40), "b".repeat(64));
        let sum = format!("{digest}  {}.tar.gz\n", spec().archive());
        let notes = |commit: &str, digest: &str| {
            format!(
                "```text\n{commit}  compiler\n{digest}  {}.tar.gz\n```\n",
                spec().archive()
            )
        };
        announced(spec(), &notes(&commit, &digest), &commit, &sum).unwrap();
        for (text, why) in [
            (
                notes("OPEN-RELEASE-COMMIT", &digest),
                "open place OPEN-RELEASE-COMMIT",
            ),
            (
                notes(&commit, "OPEN-ARCHIVE-DIGEST"),
                "open place OPEN-ARCHIVE-DIGEST",
            ),
            (
                format!("{}(`OPEN-RELEASE-COMMIT`)", notes(&commit, &digest)),
                "open place",
            ),
            (notes(&"c".repeat(40), &digest), "compiler revision"),
            (notes(&commit, &"c".repeat(64)), "digest"),
            (String::new(), "compiler revision"),
        ] {
            let error = announced(spec(), &text, &commit, &sum)
                .unwrap_err()
                .to_string();
            assert!(error.contains(why), "{error}");
        }
        assert!(announced(spec(), &notes("", &digest), "", &sum).is_err());
    }

    #[test]
    fn a_step_runs_only_with_the_bot_and_the_runtime_stays_the_latest_release() {
        let fails = || vec![Command::new("false")];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        carry_out(fails(), None, dir).unwrap();
        let bot = Bot {
            token: String::new(),
            askpass: PathBuf::new(),
        };
        assert!(carry_out(fails(), Some(bot), dir).is_err());
        let release = json!({"spec":"a","distribution":"b"});
        let steps = steps(spec(), dir, Path::new("x.tar.gz"), &release);
        let printed: Vec<String> = steps.iter().map(|s| format!("{s:?}")).collect();
        assert_eq!(printed.len(), 3);
        assert!(printed[2].contains("--latest=false") && printed[2].contains("x.tar.gz.sha256"));
    }
}
