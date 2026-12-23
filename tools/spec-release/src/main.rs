//! Assemble the public Linux CLI from a checked CLI and its actual
//! dependency set. Run the same acceptance tests on an unpacked download.
mod notices;
mod private;
mod publish;
mod verify;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TARGET: &str = "x86_64-unknown-linux-musl";
const VERSION: &str = "0.1.0";
const COMMANDS: [&str; 3] = ["check", "model", "sim"];
const USAGE: &str = "usage: spec-release build SOURCE OUTPUT | notices SOURCE | verify DIRECTORY | \
                     publish OUTPUT --entry FILE [--publish]";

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

fn manifest(spec: &str, distribution: &str, binary: &[u8], crates: u64) -> Value {
    json!({
        "name":"entaxis-spec","version":VERSION,"target":TARGET,
        "tag":format!("spec-v{VERSION}"),"spec":spec,"distribution":distribution,
        "commands":COMMANDS,"license":"Apache-2.0",
        "binary_sha256":hex(binary),"third_party_crates":crates
    })
}

/// The compiler flags that name each source by what it is, not by where it lies on this
/// computer. The places come from the locked dependencies: the directory that holds the crates
/// of the registry, and that of each crate of a pinned repository, which stays unnamed.
fn path_flags(source: &Path) -> Result<Vec<String>> {
    let metadata: Value =
        serde_json::from_slice(&execute(Command::new("cargo").current_dir(source).args([
            "metadata",
            "--frozen",
            "--format-version",
            "1",
            "--filter-platform",
            TARGET,
        ]))?)?;
    let mut places = BTreeMap::new();
    for package in metadata["packages"].as_array().ok_or("missing packages")? {
        let (name, up) = match package["source"].as_str() {
            Some(from) if from.starts_with("registry+") => ("vendor", 2),
            Some(_) => ("lib", 1),
            None => continue,
        };
        let place = package["manifest_path"]
            .as_str()
            .and_then(|m| Path::new(m).ancestors().nth(up))
            .ok_or("missing place of a crate")?;
        places.insert(place.to_owned(), name);
    }
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("no HOME")?);
    // rustc takes the last flag that fits: the widest place comes first.
    let mut flags = vec!["--remap-path-scope=all".to_owned()];
    for (place, name) in [(home, "build"), (source.to_owned(), "spec")]
        .into_iter()
        .chain(places)
    {
        let place = place.to_str().ok_or("invalid path")?;
        flags.push(format!("--remap-path-prefix={place}={name}"));
    }
    flags.extend(["-Cstrip=symbols", "-Clinker=rust-lld"].map(str::to_owned));
    Ok(flags)
}

/// Compile the public command line of `source` from an empty directory. The compile cache may
/// not answer: it would repeat an earlier result instead of proving it.
fn compile(source: &Path, commit: &str) -> Result<Vec<u8>> {
    let target = source.join("target/public");
    if target.exists() {
        fs::remove_dir_all(&target)?;
    }
    execute(
        Command::new("cargo")
            .current_dir(source)
            .env("SPEC_COMMIT", commit)
            .env("SPEC_DIRTY", "0")
            .env("SCCACHE_RECACHE", "1")
            .env("CARGO_ENCODED_RUSTFLAGS", path_flags(source)?.join("\x1f"))
            .args([
                "build",
                "--frozen",
                "--release",
                "--no-default-features",
                "-p",
                "spec-cli",
                "--bin",
                "spec",
                "--target",
                TARGET,
                "--target-dir",
            ])
            .arg(&target),
    )?;
    Ok(fs::read(target.join(TARGET).join("release/spec"))?)
}

/// What `compile` gives, once two runs gave the same bytes.
fn twice(compile: impl Fn() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    let first = compile()?;
    require(first == compile()?, "two compilations gave two binaries")?;
    println!("Two compilations from an empty directory gave the same binary.");
    Ok(first)
}

/// Build the public command line of the clean checkout `source` and pack it with its guide,
/// example and notices into `output`.
fn build(source: &Path, distribution: &Path, output: &Path) -> Result<()> {
    let commit = revision(source)?;
    let release = revision(distribution)?;
    let bytes = twice(|| compile(source, &commit))?;
    fs::create_dir_all(output)?;
    let dir = output.join(name());
    fs::create_dir(&dir)?;
    fs::create_dir(dir.join("bin"))?;
    fs::create_dir(dir.join("examples"))?;
    fs::write(dir.join("bin/spec"), &bytes)?;
    fs::set_permissions(dir.join("bin/spec"), fs::Permissions::from_mode(0o755))?;
    for (from, to) in [
        ("README.md", "README.md"),
        ("seats.spec", "examples/seats.spec"),
    ] {
        fs::copy(distribution.join("archive/spec").join(from), dir.join(to))?;
    }
    let count = notices::write(source, distribution, &dir)?;
    let manifest = manifest(&commit, &release, &bytes, count as u64);
    fs::write(
        dir.join("release.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    fs::write(dir.join("SHA256SUMS"), listing(&checksums(&dir)?))?;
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

/// Take the notices of `source` as reviewed: rewrite their tracked digests.
fn review(source: &Path, distribution: &Path) -> Result<()> {
    let tool = distribution.join("tools/spec-release");
    let dir = tool.join("target/notices");
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    notices::write(source, distribution, &dir)?;
    fs::write(tool.join("notices.sha256"), listing(&checksums(&dir)?))?;
    println!(
        "Review the difference of notices.sha256 and the texts in {}.",
        dir.display()
    );
    Ok(())
}

/// The file `SHA256SUMS` of these digests by path.
fn listing(files: &BTreeMap<String, String>) -> String {
    files
        .iter()
        .map(|(path, sum)| format!("{sum}  {path}\n"))
        .collect()
}

fn checksums(dir: &Path) -> Result<BTreeMap<String, String>> {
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
    Ok(files)
}

fn run() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("missing release root")?;
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let words: Vec<&str> = args.iter().filter_map(|a| a.to_str()).collect();
    match words.as_slice() {
        ["build", source, output] => build(&fs::canonicalize(source)?, root, Path::new(output)),
        ["notices", source] => review(&fs::canonicalize(source)?, root),
        ["verify", dir] => verify::installed(&fs::canonicalize(dir)?).map(drop),
        ["publish", output, rest @ ..] => {
            let (entry, rest) = match rest {
                ["--entry", entry, rest @ ..] => (Some(*entry), rest),
                _ => (None, rest),
            };
            let carry = match rest {
                [] => false,
                ["--publish"] => true,
                _ => return Err(USAGE.into()),
            };
            publish::publish(root, &fs::canonicalize(output)?, entry, carry)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("spec-release: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_binary_that_no_second_compilation_repeats_is_refused() {
        let runs = std::cell::Cell::new(0);
        assert!(twice(|| Ok(vec![runs.replace(runs.get() + 1)])).is_err());
        assert_eq!(runs.get(), 2);
        assert_eq!(twice(|| Ok(vec![7])).unwrap(), [7]);
    }
}
