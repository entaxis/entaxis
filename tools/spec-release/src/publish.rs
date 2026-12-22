//! Publish a built archive as the bot. Without `--publish` every check runs and the commands
//! are printed, none of them carried out.
use super::*;

const REPOSITORY: &str = "entaxis/entaxis";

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
fn steps(root: &Path, archive: &Path, release: &Value) -> Vec<Command> {
    let tag = format!("spec-v{VERSION}");
    let text = |key: &str| release[key].as_str().unwrap_or_default().to_owned();
    let command = |program: &str, args: &[&str]| {
        let mut command = Command::new(program);
        command.current_dir(root).args(args);
        command
    };
    let message = format!(
        "Entaxis Spec {VERSION}: compiler {}, distribution {}",
        text("spec"),
        text("distribution")
    );
    let url = format!("https://github.com/{REPOSITORY}.git");
    let mut create = command("gh", &["release", "create", &tag]);
    create
        .arg(archive)
        .arg(format!("{}.sha256", archive.display()));
    create.args(["-R", REPOSITORY, "--verify-tag", "--latest=false"]);
    create.args(["--title", &format!("Entaxis Spec {VERSION}")]);
    create.args(["--notes-file", &format!("notes/spec-{VERSION}.md")]);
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

pub(super) fn publish(root: &Path, output: &Path, carry: bool) -> Result<()> {
    revision(root)?;
    let archive = output.join(format!("{}.tar.gz", name()));
    let sum = format!("{}  {}.tar.gz\n", hex(&fs::read(&archive)?), name());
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
    let release = verify::installed(&unpacked.join(name()))?;
    execute(Command::new("git").current_dir(root).args([
        "merge-base",
        "--is-ancestor",
        release["distribution"].as_str().unwrap_or_default(),
        "HEAD",
    ]))?;
    require(
        fs::read_to_string(root.join(format!("notes/spec-{VERSION}.md")))?.contains(&sum),
        "the announcement does not hold the digest of this archive",
    )?;
    let bot = if carry { Some(bot(root)?) } else { None };
    carry_out(steps(root, &archive, &release), bot, &output.join(".gh"))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let steps = steps(dir, Path::new("x.tar.gz"), &release);
        let printed: Vec<String> = steps.iter().map(|s| format!("{s:?}")).collect();
        assert_eq!(printed.len(), 3);
        assert!(printed[2].contains("--latest=false") && printed[2].contains("x.tar.gz.sha256"));
    }
}
