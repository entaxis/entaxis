//! Assemble a public Linux program (`programs`) from a checked source and its actual
//! dependency set. Run the same acceptance tests on an unpacked download.
mod notices;
mod private;
mod programs;
mod publish;
mod published;
mod verify;

use programs::{Program, Unpacked};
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
const USAGE: &str = "usage: spec-release build PROGRAM SOURCE OUTPUT | notices PROGRAM SOURCE | \
                     verify PROGRAM DIRECTORY | publish PROGRAM OUTPUT --entry FILE [--publish]";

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

/// The compiler flags that name each source by what it is, not by where it lies on this
/// computer. The places come from the locked dependencies: the directory that holds the crates
/// of the registry, and that of each crate of a pinned repository, which stays unnamed.
fn path_flags(program: &Program, source: &Path) -> Result<Vec<String>> {
    let metadata: Value = serde_json::from_slice(&execute(
        Command::new("cargo")
            .current_dir(source.join(program.workspace))
            .args([
                "metadata",
                "--frozen",
                "--format-version",
                "1",
                "--filter-platform",
                TARGET,
            ]),
    )?)?;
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
    for (place, name) in [
        (home.clone(), "build"),
        (home.join(".rustup"), "rust"),
        (source.to_owned(), program.key),
    ]
    .into_iter()
    .chain(places)
    {
        let place = place.to_str().ok_or("invalid path")?;
        flags.push(format!("--remap-path-prefix={place}={name}"));
    }
    flags.extend(["-Cstrip=symbols", "-Clinker=rust-lld"].map(str::to_owned));
    Ok(flags)
}

/// Compile the public form of the program from an empty directory. The compile cache may not
/// answer: it would repeat an earlier result instead of proving it.
fn compile(program: &Program, source: &Path, commit: &str) -> Result<Vec<u8>> {
    let target = source.join("target/public");
    if target.exists() {
        fs::remove_dir_all(&target)?;
    }
    execute(
        Command::new("cargo")
            .current_dir(source.join(program.workspace))
            .env(program.stamp[0], commit)
            .env(program.stamp[1], "0")
            .env("SCCACHE_RECACHE", "1")
            .env(
                "CARGO_ENCODED_RUSTFLAGS",
                path_flags(program, source)?.join("\x1f"),
            )
            .args([
                "build",
                "--frozen",
                "--release",
                "-p",
                program.package,
                "--bin",
                program.binary,
                "--target",
                TARGET,
                "--target-dir",
            ])
            .arg(&target)
            .args(program.form()),
    )?;
    Ok(fs::read(
        target.join(TARGET).join("release").join(program.binary),
    )?)
}

/// What `compile` gives, once two runs gave the same bytes.
fn twice(compile: impl Fn() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    let first = compile()?;
    require(first == compile()?, "two compilations gave two binaries")?;
    println!("Two compilations from an empty directory gave the same binary.");
    Ok(first)
}

/// Build the program from the clean checkout `source` and pack it with its guide, example and
/// notices into `output`.
fn build(
    program: &'static Program,
    source: &Path,
    distribution: &Path,
    output: &Path,
) -> Result<()> {
    readme_current(
        program,
        &fs::read_to_string(distribution.join("README.md"))?,
    )?;
    let commit = revision(source)?;
    let release = revision(distribution)?;
    let bytes = twice(|| compile(program, source, &commit))?;
    fs::create_dir_all(output)?;
    let name = program.archive();
    let dir = output.join(&name);
    fs::create_dir(&dir)?;
    let unpacked = Unpacked {
        program,
        dir: &dir,
        near: output,
    };
    let bin = unpacked.binary();
    fs::create_dir(dir.join("bin"))?;
    fs::write(&bin, &bytes)?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755))?;
    unpacked.write_files(&dir)?;
    let count = notices::write(program, source, distribution, &dir)?;
    let manifest = program.release(&commit, &release, &bytes, count as u64);
    fs::write(
        dir.join("release.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    fs::write(dir.join("SHA256SUMS"), listing(&checksums(&dir)?))?;
    verify::installed(&unpacked)?;
    let tar = format!("{name}.tar.gz");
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
                &name,
            ]),
    )?;
    let checksum = format!("{}  {tar}\n", hex(&fs::read(output.join(&tar))?));
    fs::write(output.join(format!("{tar}.sha256")), &checksum)?;
    print!("{checksum}");
    Ok(())
}

/// Take the notices of `source` as reviewed: rewrite their tracked digests.
fn review(program: &Program, source: &Path, distribution: &Path) -> Result<()> {
    let tool = distribution.join("tools/spec-release");
    let dir = tool.join("target/notices");
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    notices::write(program, source, distribution, &dir)?;
    let digests = format!("notices/{}.sha256", program.key);
    fs::write(tool.join(&digests), listing(&checksums(&dir)?))?;
    println!(
        "Review the difference of {digests} and the texts in {}.",
        dir.display()
    );
    Ok(())
}

/// Refuses any build or publication whose distribution `README.md` does not name
/// the current program title/version heading and its release notes path.
pub(crate) fn readme_current(program: &Program, readme: &str) -> Result<()> {
    let heading = format!("## {} {}", program.title, program.version);
    let notes = format!("({})", program.announcement());
    require(
        readme.lines().any(|line| line.trim() == heading),
        &format!("README.md is stale: missing heading `{heading}`"),
    )?;
    require(
        readme.contains(&notes),
        &format!("README.md is stale: missing link `{notes}`"),
    )?;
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

/// This repository, by the place of the program in it, `tools/spec-release/target/release/`. The
/// worker compiles it under another path than the one it is brought back to.
fn root(program: &Path) -> Result<PathBuf> {
    program
        .ancestors()
        .nth(5)
        .filter(|root| root.join("tools/spec-release/Cargo.toml").is_file())
        .map(Path::to_owned)
        .ok_or_else(|| "this program does not lie where its repository builds it".into())
}

fn run() -> Result<()> {
    let root = &root(&std::env::current_exe()?)?;
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let words: Vec<&str> = args.iter().filter_map(|a| a.to_str()).collect();
    match words.as_slice() {
        ["build", program, source, output] => {
            let output = std::path::absolute(output)?;
            build(
                programs::find(program)?,
                &fs::canonicalize(source)?,
                root,
                &output,
            )
        }
        ["notices", program, source] => {
            review(programs::find(program)?, &fs::canonicalize(source)?, root)
        }
        ["verify", program, dir] => {
            let dir = fs::canonicalize(dir)?;
            verify::installed(&Unpacked {
                program: programs::find(program)?,
                dir: &dir,
                near: dir.parent().ok_or(USAGE)?,
            })
            .map(drop)
        }
        ["publish", program, output, rest @ ..] => {
            let (entry, rest) = match rest {
                ["--entry", entry, rest @ ..] => (Some(*entry), rest),
                _ => (None, rest),
            };
            let carry = match rest {
                [] => false,
                ["--publish"] => true,
                _ => return Err(USAGE.into()),
            };
            publish::publish(
                programs::find(program)?,
                root,
                &fs::canonicalize(output)?,
                entry,
                carry,
            )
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
    fn the_repository_is_found_from_the_place_of_the_program() {
        let tool = Path::new(env!("CARGO_MANIFEST_DIR"));
        let program = tool.join("target/release/spec-release");
        assert_eq!(root(&program).unwrap(), tool.ancestors().nth(2).unwrap());
        assert!(root(&tool.join("spec-release")).is_err());
    }

    #[test]
    fn a_binary_that_no_second_compilation_repeats_is_refused() {
        let runs = std::cell::Cell::new(0);
        assert!(twice(|| Ok(vec![runs.replace(runs.get() + 1)])).is_err());
        assert_eq!(runs.get(), 2);
        assert_eq!(twice(|| Ok(vec![7])).unwrap(), [7]);
    }

    #[test]
    fn stale_readme_is_refused_and_current_readme_matches_every_program() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap();
        let readme = fs::read_to_string(repo.join("README.md")).unwrap();
        for program in &programs::PROGRAMS {
            readme_current(program, &readme).unwrap_or_else(|e| panic!("{}: {e}", program.key));
            let stale = readme.replace(program.version, "0.0.0");
            assert!(
                readme_current(program, &stale).is_err(),
                "stale README must be refused for {}",
                program.key
            );
        }
    }
}
