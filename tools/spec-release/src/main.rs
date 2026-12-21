//! Assemble the public Linux preview from a checked CLI and its actual
//! dependency set. Run the same acceptance tests on an unpacked download.
mod notices;
mod verify;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TARGET: &str = "x86_64-unknown-linux-musl";
const VERSION: &str = "0.1.0-preview.1";

fn require(ok: bool, why: &str) -> Result<()> {
    if !ok {
        return Err(why.to_owned().into());
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn execute(command: &mut Command) -> Result<Vec<u8>> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "{} exited {}\n{}",
            command.get_program().to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(output.stdout)
}

fn line(command: &mut Command) -> Result<String> {
    Ok(String::from_utf8(execute(command)?)?.trim().to_owned())
}

fn revision(root: &Path) -> Result<String> {
    let git = || {
        let mut command = Command::new("git");
        command.current_dir(root);
        command
    };
    let status = line(git().args(["status", "--porcelain"]))?;
    require(status.is_empty(), "release inputs have uncommitted changes")?;
    let head = line(git().args(["rev-parse", "HEAD"]))?;
    require(valid_commit(&head), "expected a complete commit ID")?;
    Ok(head)
}

fn valid_commit(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn name() -> String {
    format!("entaxis-spec-{VERSION}-{TARGET}")
}

fn package(
    source: &Path,
    exe: &Path,
    distribution: &Path,
    musl: &Path,
    output: &Path,
) -> Result<()> {
    let commit = revision(source)?;
    let release = revision(distribution)?;
    let binary = fs::canonicalize(exe)?;
    require(
        binary.starts_with(source),
        "preview binary must be built in the source checkout",
    )?;
    let bytes = fs::read(&binary)?;
    verify::elf(&bytes)?;
    verify::version(&binary, &commit)?;
    fs::create_dir_all(output)?;
    let dir = output.join(name());
    fs::create_dir(&dir)?;
    fs::create_dir(dir.join("bin"))?;
    fs::create_dir(dir.join("examples"))?;
    fs::copy(&binary, dir.join("bin/spec"))?;
    fs::copy(
        distribution.join("archive/spec/README.md"),
        dir.join("README.md"),
    )?;
    fs::copy(
        distribution.join("archive/spec/seats.spec"),
        dir.join("examples/seats.spec"),
    )?;
    let count = notices::write(source, distribution, &dir, musl)?;
    let manifest = json!({
        "name":"entaxis-spec","version":VERSION,"target":TARGET,
        "tag":format!("spec-v{VERSION}"),"spec":commit,"distribution":release,
        "commands":["check","model","sim"],"license":"Apache-2.0",
        "binary_sha256":hex(&bytes),"third_party_crates":count
    });
    fs::write(
        dir.join("release.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    fs::write(dir.join("SHA256SUMS"), checksums(&dir)?)?;
    verify::installed(&dir)?;
    let tar = format!("{}.tar.gz", name());
    require(!output.join(&tar).exists(), "archive already exists")?;
    execute(
        Command::new("tar")
            .current_dir(output)
            .env_remove("TAR_OPTIONS")
            .env_remove("GZIP")
            .env("LC_ALL", "C")
            .args([
                "--format=ustar",
                "--sort=name",
                "--mtime=@0",
                "--owner=0",
                "--group=0",
                "--numeric-owner",
                "--mode=u+rwX,go+rX,go-w",
                "-czf",
                &tar,
                &name(),
            ]),
    )?;
    let checksum = format!("{}  {tar}\n", hex(&fs::read(output.join(&tar))?));
    fs::write(output.join(format!("{tar}.sha256")), &checksum)?;
    print!("{checksum}");
    Ok(())
}

fn checksums(dir: &Path) -> Result<String> {
    let mut files = BTreeMap::new();
    fn visit(root: &Path, path: &Path, files: &mut BTreeMap<String, String>) -> Result<()> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                visit(root, &path, files)?;
                continue;
            }
            require(kind.is_file(), "archive inputs must be regular files")?;
            let rel = path.strip_prefix(root)?.to_str().ok_or("invalid path")?;
            require(!rel.contains(['\n', '\r', '\\']), "unprintable file name")?;
            if rel != "SHA256SUMS" {
                files.insert(rel.to_owned(), hex(&fs::read(path)?));
            }
        }
        Ok(())
    }
    visit(dir, dir, &mut files)?;
    Ok(files
        .into_iter()
        .map(|(path, sum)| format!("{sum}  {path}\n"))
        .collect())
}

fn run() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [cmd, dir] if cmd == Path::new("verify") => verify::installed(&dir.canonicalize()?),
        [cmd, source, bin, musl, output] if cmd == Path::new("package") => {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(2)
                .ok_or("missing release root")?;
            package(&source.canonicalize()?, bin, root, musl, output)
        }
        _ => Err(
            "usage: spec-release package SOURCE BINARY MUSL-COPYRIGHT OUTPUT | verify DIRECTORY"
                .into(),
        ),
    }
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("spec-release: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
