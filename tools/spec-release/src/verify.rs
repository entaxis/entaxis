use super::*;

/// What the guide of Entaxis Spec UI shows, in its order: take the unit and the kit out of the
/// program, install the unit, read the kit and the screen, check and build the page.
const SHELF: [&str; 6] = [
    "spec-ui source build/ui",
    "spec install build/ui/.model",
    "spec read jsx build/ui/kit --with build/ui/.model --option package=ui::kit --out build/kit",
    "spec read jsx screens --with build/ui/.model --with build/kit --option package=shelf --out build/screens",
    "spec check",
    "spec build --target ui-web",
];

/// A static PIE can have a dynamic segment without an interpreter or
/// shared dependencies. Check the ELF header and both ways to import one. The files of
/// `public` are left out of the search for private text; the answer names those it held.
pub(super) fn elf<'a>(
    data: &[u8],
    public: &'a [published::File],
    full_binary: bool,
) -> Result<Vec<&'a published::File>> {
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
    if !full_binary {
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
    }
    let (rest, held) = published::without(data, public);
    let found = if full_binary {
        private::find_full(&rest)
    } else {
        private::find(&rest)
    };
    if let Some(form) = found {
        return Err(format!("the binary names {form} ({})", private::scope()).into());
    }
    Ok(held)
}

fn version(unpacked: &Unpacked, commit: &str) -> Result<()> {
    let said = execute(
        Command::new(unpacked.binary())
            .env_clear()
            .args(["--version", "--json"]),
    )?;
    require(
        valid_commit(commit) && says(unpacked.program, &serde_json::from_slice(&said)?, commit),
        "version or revision mismatch",
    )
}

/// Whether `said` names this version, a clean checkout of `commit` and nothing the table does
/// not know.
fn says(program: &Program, said: &Value, commit: &str) -> bool {
    let mut expected = json!({"commit":commit,"version":program.version,"dirty":false});
    for key in program.says {
        if said[key].is_null() {
            return false;
        }
        expected[key] = said[key].clone();
    }
    *said == expected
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

/// The help names the program and lists the commands of the table and no other.
fn help(unpacked: &Unpacked) -> Result<()> {
    let program = unpacked.program;
    let help = String::from_utf8(execute(
        Command::new(unpacked.binary()).env_clear().arg("--help"),
    )?)?;
    require(
        help.contains(program.title) && !help.to_ascii_lowercase().contains("preview"),
        "expected the stable CLI",
    )?;
    require(
        commands(&help) == program.commands,
        "a command outside the public release",
    )
}

/// The page of the example of Entaxis Spec UI comes out of the guide's steps, with nothing but
/// the two unpacked releases.
pub(super) fn shelf(unpacked: &Unpacked) -> Result<()> {
    let program = unpacked.program;
    let mut path = vec![unpacked.dir.join("bin")];
    if let Some(key) = program.beside {
        let other = programs::find(key)?;
        let bin = unpacked.near.join(other.archive()).join("bin");
        if !bin.join(other.binary).is_file() {
            return Err(format!(
                "the example needs {}: unpack it into {}",
                other.archive(),
                unpacked.near.display()
            )
            .into());
        }
        path.push(bin);
    }
    let path = std::env::join_paths(path)?;
    let work = unpacked.near.join(format!("{}-example", program.archive()));
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    unpacked.write_files(&work)?;
    for step in SHELF {
        let words: Vec<&str> = step.split(' ').collect();
        // The program is found on the PATH of this process, so its place is given.
        let place = std::env::split_paths(&path)
            .map(|dir| dir.join(words[0]))
            .find(|place| place.is_file())
            .ok_or("a step of the example names no released program")?;
        execute(
            Command::new(place)
                .env_clear()
                .env("PATH", &path)
                .env("XDG_DATA_HOME", work.join("data"))
                .current_dir(work.join("examples/shelf"))
                .args(&words[1..]),
        )
        .map_err(|e| format!("{step}: {e}"))?;
    }
    let out = work.join("examples/shelf/out/ui-web");
    let page = fs::read_to_string(out.join("index.html"))?;
    require(
        page.contains(">Reading list</h1>") && page.contains(">Solaris</li>"),
        "the page of the example does not show its screen",
    )?;
    require(
        out.join("app.css").is_file() && out.join("app.js").is_file(),
        "the page of the example lacks its style or its program",
    )?;
    fs::remove_dir_all(&work)?;
    Ok(())
}

pub(super) fn seats(unpacked: &Unpacked) -> Result<()> {
    let run = |args: &[&str]| {
        execute(
            Command::new(unpacked.binary())
                .env_clear()
                .current_dir(unpacked.dir)
                .args(args),
        )
    };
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
/// static binary that names nothing private. A correct `SHA256SUMS` proves none of that. The
/// answer is the manifest and a line for each public file the search left out.
fn files(unpacked: &Unpacked, notices: &BTreeMap<String, String>) -> Result<(Value, Vec<String>)> {
    let (program, dir) = (unpacked.program, unpacked.dir);
    let found = checksums(dir)?;
    require(
        fs::read_to_string(dir.join("SHA256SUMS"))? == listing(&found),
        "installed file set or digest mismatch",
    )?;
    let bytes = fs::read(unpacked.binary())?;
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
        crates > 0
            && release
                == program.release(
                    commit(program.key)?,
                    commit("distribution")?,
                    &bytes,
                    crates,
                ),
        "invalid release manifest",
    )?;
    let mut expected = notices.clone();
    let binary = format!("bin/{}", program.binary);
    let own = [(binary.as_str(), &bytes[..]), ("release.json", &text)];
    for (name, data) in program.files.iter().copied().chain(own) {
        expected.insert(name.into(), hex(data));
    }
    for name in expected.keys().chain(found.keys()) {
        if expected.get(name) != found.get(name) {
            return Err(format!("{name} is not the file this release publishes").into());
        }
    }
    let public = match program.carries {
        Some(repository) => published::files(
            &unpacked
                .near
                .join(format!("{}-published", program.archive())),
            &format!("https://github.com/{repository}.git"),
            commit(program.key)?,
        )?,
        None => Vec::new(),
    };
    let held = elf(&bytes, &public, program.full_binary)?;
    let held = held.iter().map(|f| format!("{}  {}", f.blob, f.path));
    Ok((release.clone(), held.collect()))
}

pub(super) fn installed(unpacked: &Unpacked) -> Result<Value> {
    let program = unpacked.program;
    let (release, held) = files(unpacked, &notices::tracked(program)?)?;
    let commit = release[program.key].as_str().ok_or("missing commit")?;
    version(unpacked, commit)?;
    help(unpacked)?;
    (program.example)(unpacked)?;
    println!(
        "Verified the binary, revision, texts, notices, the example and the commands {}.",
        program.commands.join(", ")
    );
    println!("Private text in the binary: none ({}).", private::scope());
    if let Some(repository) = program.carries {
        println!(
            "Not searched: {} files the binary carries as {repository} publishes them at {commit}:",
            held.len()
        );
        for file in held {
            println!("  {file}");
        }
    }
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
        let elf = |bytes: &[u8]| super::elf(bytes, &[], false).map(drop);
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
            ("another version", |d| release(d, "version", json!("0.0.0"))),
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
            ("a private repository in the binary", |d| {
                plant(d, b"\0source at https://github.com/entaxis/spec.git\0")
            }),
        ];
        let program = programs::find("spec").unwrap();
        let files = |dir: &Path, notices| {
            super::files(
                &Unpacked {
                    program,
                    dir,
                    near: dir,
                },
                notices,
            )
        };
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/altered");
        let _ = fs::remove_dir_all(&base);
        let notices = BTreeMap::from([("licenses/a.txt".to_owned(), hex(b"The terms.\n"))]);
        let made = |name: &str| {
            let dir = base.join(name.replace(' ', "-"));
            for (name, bytes) in program.files {
                write(&dir, name, bytes);
            }
            write(&dir, "licenses/a.txt", b"The terms.\n");
            write(&dir, "bin/spec", &binary());
            let release = program.release(&"a".repeat(40), &"b".repeat(40), &binary(), 7);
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
    fn the_guide_shows_the_steps_the_check_runs() {
        let guide = programs::find("spec-ui").unwrap().files[0].1;
        let shown: Vec<&str> = std::str::from_utf8(guide)
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("spec-ui source ") || l.starts_with("spec "))
            .collect();
        assert_eq!(shown, SHELF);
    }

    #[test]
    fn a_program_says_its_revision_and_what_the_table_names() {
        let commit = "a".repeat(40);
        for key in ["spec", "spec-ui"] {
            let program = programs::find(key).unwrap();
            let said = json!({"commit":commit,"version":program.version,"dirty":false});
            let mut right = said.clone();
            for extra in program.says {
                right[*extra] = json!({"example":"ok"});
            }
            let mut extra_unknown = right.clone();
            extra_unknown["unexpected"] = json!(true);
            assert!(says(program, &right, &commit), "{key}");
            assert!(!says(program, &said, &commit), "{key}");
            assert!(!says(program, &extra_unknown, &commit), "{key}");
            assert!(!says(program, &right, &"b".repeat(40)), "{key}");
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
