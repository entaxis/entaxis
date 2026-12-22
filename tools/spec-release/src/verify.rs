use super::*;

const README: &[u8] = include_bytes!("../../../archive/spec/README.md");
const EXAMPLE: &[u8] = include_bytes!("../../../archive/spec/seats.spec");

/// A static PIE can have a dynamic segment without an interpreter or
/// shared dependencies. Check the ELF header and both ways to import one.
pub(super) fn elf(data: &[u8]) -> Result<()> {
    require(
        data.starts_with(b"\x7fELF\x02\x01\x01") && data.get(18..20) == Some(&[62, 0]),
        "expected x86-64 ELF64",
    )?;
    let field = |at: usize, n: usize| -> Result<usize> {
        let v = data
            .get(at..at.checked_add(n).ok_or("offset overflow")?)
            .ok_or("truncated ELF")?;
        Ok(v.iter().rev().fold(0usize, |x, &b| x << 8 | b as usize))
    };
    let start = field(32, 8)?;
    let stride = field(54, 2)?;
    let count = field(56, 2)?;
    require(
        stride == 56
            && count > 0
            && start
                .checked_add(stride * count)
                .is_some_and(|end| end <= data.len()),
        "invalid program headers",
    )?;
    let mut load = false;
    for i in 0..count {
        let header = start + i * stride;
        match field(header, 4)? {
            1 => load = true,
            3 => return Err("unexpected ELF interpreter".into()),
            2 => {
                let offset = field(header + 8, 8)?;
                let size = field(header + 32, 8)?;
                require(
                    size % 16 == 0
                        && offset
                            .checked_add(size)
                            .is_some_and(|end| end <= data.len()),
                    "invalid dynamic section",
                )?;
                for j in (offset..offset + size).step_by(16) {
                    require(field(j, 8)? != 1, "unexpected shared library")?;
                }
            }
            _ => {}
        }
    }
    require(load, "missing loadable segment")?;
    for marker in [
        "[workspace.dependencies]",
        "[package]\nname =",
        "UNLICENSED",
    ] {
        require(
            !data
                .windows(marker.len())
                .any(|window| window == marker.as_bytes()),
            "build metadata in binary",
        )?;
    }
    if let Some(form) = private::find(data) {
        return Err(format!("the binary names {form} ({})", private::scope()).into());
    }
    Ok(())
}

pub(super) fn version(bin: &Path, commit: &str) -> Result<()> {
    let v: Value = serde_json::from_slice(&execute(
        Command::new(bin).env_clear().args(["--version", "--json"]),
    )?)?;
    require(
        valid_commit(commit) && v == json!({"commit":commit,"version":VERSION,"dirty":false}),
        "version or revision mismatch",
    )
}

/// The commands a help text lists.
fn commands(help: &str) -> Vec<&str> {
    help.lines()
        .skip_while(|l| *l != "Commands:")
        .skip(1)
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.strip_prefix("  ")?.split(' ').next())
        .filter(|name| !name.is_empty() && *name != "help")
        .collect()
}

fn example(bin: &Path, dir: &Path) -> Result<()> {
    let run = |args: &[&str]| execute(Command::new(bin).env_clear().current_dir(dir).args(args));
    let help = String::from_utf8(run(&["--help"])?)?;
    require(
        help.contains("Entaxis Spec") && !help.to_ascii_lowercase().contains("preview"),
        "expected the stable CLI",
    )?;
    require(
        commands(&help) == COMMANDS,
        "a command outside the public release",
    )?;
    let checked: Value =
        serde_json::from_slice(&run(&["check", "--json", "examples/seats.spec"])?)?;
    require(
        checked["digest"].is_string() && checked["diagnostics"] == json!([]),
        "failed check",
    )?;
    let model: Value = serde_json::from_slice(&run(&["model", "--v2", "examples/seats.spec"])?)?;
    require(
        model["version"] == "spec-model/2",
        "unexpected model version",
    )?;
    let trace = String::from_utf8(run(&[
        "sim",
        "examples/seats.spec",
        "--member",
        "Seats/matinee",
    ])?)?;
    check_trace(&trace)
}

fn check_trace(trace: &str) -> Result<()> {
    let steps = trace
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(steps.len() == 3, "expected three trace entries")?;
    for (i, (event, booked)) in [("reserve", "2"), ("cancel", "1"), ("reserve", "3")]
        .iter()
        .enumerate()
    {
        let step = &steps[i];
        require(
            step["step"] == i + 1
                && step["outcome"] == "moved"
                && step["event"] == *event
                && step["set"]["booked"] == *booked,
            "unexpected reservation trace",
        )?;
    }
    Ok(())
}

/// Every file of an unpacked release is the one this repository expects: the guide and the
/// example it tracks, the notices whose digests it tracks, the manifest of this release, and a
/// static binary that names nothing private. A correct `SHA256SUMS` proves none of that.
fn files(dir: &Path, notices: &BTreeMap<String, String>) -> Result<()> {
    let found = checksums(dir)?;
    require(
        fs::read_to_string(dir.join("SHA256SUMS"))? == listing(&found),
        "installed file set or digest mismatch",
    )?;
    let bytes = fs::read(dir.join("bin/spec"))?;
    let text = fs::read(dir.join("release.json"))?;
    let release: Value = serde_json::from_slice(&text)?;
    let commit = |key: &str| {
        release[key]
            .as_str()
            .filter(|c| valid_commit(c))
            .ok_or_else(|| format!("release.json holds no commit at {key}"))
    };
    let crates = release["third_party_crates"].as_u64().unwrap_or_default();
    require(
        crates > 0 && release == manifest(commit("spec")?, commit("distribution")?, &bytes, crates),
        "invalid release manifest",
    )?;
    let mut expected = notices.clone();
    for (name, data) in [
        ("README.md", README),
        ("examples/seats.spec", EXAMPLE),
        ("bin/spec", &bytes),
        ("release.json", &text),
    ] {
        expected.insert(name.into(), hex(data));
    }
    for name in expected.keys().chain(found.keys()) {
        if expected.get(name) != found.get(name) {
            return Err(format!("{name} is not the file this release publishes").into());
        }
    }
    elf(&bytes)
}

pub(super) fn installed(dir: &Path) -> Result<Value> {
    files(dir, &notices::tracked()?)?;
    let release: Value = serde_json::from_slice(&fs::read(dir.join("release.json"))?)?;
    let bin = dir.join("bin/spec");
    version(&bin, release["spec"].as_str().ok_or("missing commit")?)?;
    example(&bin, dir)?;
    println!("Verified the binary, revision, texts, notices and all three commands.");
    println!("Private text in the binary: none ({}).", private::scope());
    Ok(release)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest file `elf` takes.
    fn binary() -> Vec<u8> {
        let mut bytes = vec![0u8; 192];
        bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        bytes[18] = 62;
        bytes[32] = 64;
        bytes[54] = 56;
        bytes[56] = 2;
        bytes[64] = 1;
        bytes[120] = 2;
        bytes[128] = 176;
        bytes[152] = 16;
        bytes
    }

    #[test]
    fn truncated_headers_and_dynamic_dependencies_fail() {
        let mut bytes = binary();
        elf(&bytes).unwrap();
        for n in 0..bytes.len() {
            assert!(elf(&bytes[..n]).is_err());
        }
        bytes[176] = 1;
        assert!(elf(&bytes).is_err());
        bytes[120] = 3;
        assert!(elf(&bytes).is_err());
        bytes[120] = 0;
        bytes.extend(b"[workspace.dependencies]");
        assert!(elf(&bytes).is_err());
    }

    /// Archives altered as a careless or hostile hand would, with the sums and the manifest
    /// made to fit where that is the point.
    #[test]
    fn altered_archives_are_refused() {
        type Alter = fn(&Path);
        let write = |dir: &Path, name: &str, data: &[u8]| {
            fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
            fs::write(dir.join(name), data).unwrap();
        };
        fn sums(dir: &Path) {
            fs::write(dir.join("SHA256SUMS"), listing(&checksums(dir).unwrap())).unwrap();
        }
        fn release(dir: &Path, key: &str, value: Value) {
            let path = dir.join("release.json");
            let mut release: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            release[key] = value;
            fs::write(path, release.to_string()).unwrap();
            sums(dir);
        }
        fn append(dir: &Path, name: &str, data: &[u8]) {
            let mut all = fs::read(dir.join(name)).unwrap();
            all.extend(data);
            fs::write(dir.join(name), all).unwrap();
        }
        fn plant(dir: &Path, text: &[u8]) {
            append(dir, "bin/spec", text);
            release(
                dir,
                "binary_sha256",
                json!(hex(&fs::read(dir.join("bin/spec")).unwrap())),
            );
        }
        let cases: [(&str, Alter); 11] = [
            ("a changed file", |d| append(d, "README.md", b"More.\n")),
            ("an extra file", |d| {
                fs::write(d.join("extra"), "x").unwrap()
            }),
            ("an extra file with its sum", |d| {
                fs::write(d.join("extra"), "x").unwrap();
                sums(d);
            }),
            ("no notice", |d| {
                fs::remove_file(d.join("licenses/a.txt")).unwrap()
            }),
            ("no notice and no sum of it", |d| {
                fs::remove_file(d.join("licenses/a.txt")).unwrap();
                sums(d);
            }),
            ("another version", |d| release(d, "version", json!("0.2.0"))),
            ("a further claim", |d| release(d, "audited", json!(true))),
            ("a private path in the guide", |d| {
                append(d, "README.md", b"/home/someone/project\n");
                sums(d);
            }),
            ("a cut notice", |d| {
                fs::write(d.join("licenses/a.txt"), "The").unwrap();
                sums(d);
            }),
            ("a private path in the binary", |d| {
                plant(d, b"\0compiled in /home/someone/project\0")
            }),
            ("an internal record in the binary", |d| {
                plant(d, b"\0it is not checked yet (D123), wait\0")
            }),
        ];
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/altered");
        let _ = fs::remove_dir_all(&base);
        let notices = BTreeMap::from([("licenses/a.txt".to_owned(), hex(b"The terms.\n"))]);
        let made = |name: &str| {
            let dir = base.join(name.replace(' ', "-"));
            write(&dir, "README.md", README);
            write(&dir, "examples/seats.spec", EXAMPLE);
            write(&dir, "licenses/a.txt", b"The terms.\n");
            write(&dir, "bin/spec", &binary());
            let release = manifest(&"a".repeat(40), &"b".repeat(40), &binary(), 7);
            write(&dir, "release.json", release.to_string().as_bytes());
            sums(&dir);
            dir
        };
        files(&made("as made"), &notices).unwrap();
        for (name, alter) in cases {
            let dir = made(name);
            alter(&dir);
            assert!(files(&dir, &notices).is_err(), "{name}");
        }
    }

    #[test]
    fn the_commands_of_a_help_text() {
        let help = "Entaxis Spec.\n\nUsage: spec\n\nCommands:\n  check  Check files\n         \
                    and more\n  sim    Run\n  help   Print\n\nOptions:\n  -V  x\n";
        assert_eq!(commands(help), ["check", "sim"]);
    }

    #[test]
    fn reject_skips_extra_commands_and_wrong_values() {
        let trace = [("reserve", "2"), ("cancel", "1"), ("reserve", "3")]
            .iter()
            .enumerate()
            .map(|(i, (event, booked))| {
                json!({"step":i+1,"event":event,"outcome":"moved","set":{"booked":booked}})
                    .to_string()
                    + "\n"
            })
            .collect::<String>();
        check_trace(&trace).unwrap();
        assert!(check_trace("").is_err());
        assert!(check_trace(&(trace.clone() + &trace)).is_err());
        assert!(check_trace(&trace.replace("cancel", "reserve")).is_err());
        assert!(check_trace(&trace.replace("\"3\"", "\"2\"")).is_err());
    }
}
