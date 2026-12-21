//! Obtain licenses for the target's normal dependencies only. Cross-check
//! cargo-about against Cargo and retain the original bundled notices.
use super::*;

const MUSL: &str = "f9bc4423732350eb0b3f7ed7e91d530298476f8fec0c6c427a1c04ade22655af";

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("expected text at {key}").into())
}

fn key(pkg: &Value) -> Result<String> {
    Ok(format!(
        "{} v{}",
        field(pkg, "name")?,
        field(pkg, "version")?
    ))
}

fn cargo_packages(tree: &str) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for row in tree.lines() {
        let mut words = row.split_whitespace();
        let name = words.next().ok_or("missing crate name")?;
        let version = words.next().ok_or("missing crate version")?;
        require(version.starts_with('v'), "unexpected Cargo version")?;
        // Checked-in crates and private git dependencies are first-party.
        if !matches!(words.next(), None | Some("(*)" | "(proc-macro)")) {
            continue;
        }
        names.insert(format!("{name} {version}"));
    }
    require(!names.is_empty(), "empty dependency tree")?;
    Ok(names)
}

fn heading(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    [
        "LICENSE",
        "LICENCE",
        "NOTICE",
        "COPYING",
        "COPYRIGHT",
        "AUTHORS",
        "UNLICENSE",
    ]
    .iter()
    .any(|label| upper.starts_with(label))
}

fn original_files(root: &Path, out: &mut String) -> Result<()> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "unexpected crate filename")?;
        if heading(&name) {
            require(!entry.file_type()?.is_symlink(), "license symlink")?;
            if entry.file_type()?.is_file() {
                paths.push(entry.path())
            } else if entry.file_type()?.is_dir() {
                for child in fs::read_dir(entry.path())? {
                    let child = child?;
                    require(
                        child.file_type()?.is_file(),
                        "non-file in license directory",
                    )?;
                    paths.push(child.path());
                }
            }
        }
    }
    paths.sort();
    for path in paths {
        let label = path
            .strip_prefix(root)?
            .to_str()
            .ok_or("invalid notice path")?;
        let text = fs::read_to_string(&path)?;
        out.push_str(&format!("\n{label}\n{text}\n"));
    }
    Ok(())
}

fn write_dependencies(source: &Path, distribution: &Path, dir: &Path) -> Result<usize> {
    let manifest = source.join("crates/cli/Cargo.toml");
    let about = execute(
        Command::new("cargo")
            .current_dir(source)
            .args([
                "about",
                "generate",
                "--frozen",
                "--fail",
                "--target",
                TARGET,
                "--no-default-features",
                "--format",
                "json",
                "--manifest-path",
            ])
            .arg(&manifest)
            .arg("--config")
            .arg(distribution.join("tools/spec-release/about.toml")),
    )?;
    let tree = line(
        Command::new("cargo")
            .current_dir(source)
            .args([
                "tree",
                "--frozen",
                "--edges",
                "normal",
                "--prefix",
                "none",
                "--format",
                "{p}",
                "--target",
                TARGET,
                "--no-default-features",
                "--manifest-path",
            ])
            .arg(manifest),
    )?;
    let expected = cargo_packages(&tree)?;
    let report: Value = serde_json::from_slice(&about)?;
    let mut ids = BTreeSet::new();
    let mut entries = BTreeMap::new();
    for item in report["crates"].as_array().ok_or("missing crates")? {
        let pkg = &item["package"];
        let name = key(pkg)?;
        require(
            field(pkg, "source")?.starts_with("registry+"),
            "unexpected source in external notices",
        )?;
        let root = Path::new(field(pkg, "manifest_path")?)
            .parent()
            .ok_or("missing crate root")?;
        let mut text = format!("\n=== {name} ===\n{}\n", field(pkg, "license")?);
        original_files(root, &mut text)?;
        require(entries.insert(name, text).is_none(), "duplicate dependency")?;
    }
    require(
        expected == entries.keys().cloned().collect(),
        "notices do not cover the target dependency set",
    )?;
    let mut notices = String::from("Third-party licenses and notices\n");
    for license in report["licenses"].as_array().ok_or("missing licenses")? {
        let text = field(license, "text")?;
        let mut names = BTreeSet::new();
        for entry in license["used_by"]
            .as_array()
            .ok_or("missing attributions")?
        {
            names.insert(key(&entry["crate"])?);
        }
        require(!text.is_empty() && !names.is_empty(), "empty license")?;
        ids.extend(names.iter().cloned());
        notices.push_str(&format!(
            "\n{}\n{}\n\n{text}\n",
            field(license, "id")?,
            names.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    require(ids == expected, "missing license attribution")?;
    for text in entries.values() {
        notices.push_str(text)
    }
    fs::write(dir.join("third-party.txt"), notices)?;
    Ok(entries.len())
}

pub(super) fn write(source: &Path, distribution: &Path, dir: &Path, musl: &Path) -> Result<usize> {
    let root = PathBuf::from(line(Command::new("rustc").args(["--print", "sysroot"]))?)
        .join("share/doc/rust");
    let licenses = dir.join("licenses");
    fs::create_dir(&licenses)?;
    require(
        hex(&fs::read(musl)?) == MUSL,
        "expected the musl 1.2.5 COPYRIGHT file",
    )?;
    fs::copy(musl, licenses.join("musl.txt"))?;
    fs::copy(root.join("licenses/Apache-2.0.txt"), dir.join("LICENSE"))?;
    fs::copy(
        root.join("COPYRIGHT-library.html"),
        licenses.join("COPYRIGHT-library.html"),
    )?;
    fs::create_dir(licenses.join("licenses"))?;
    for f in fs::read_dir(root.join("licenses"))? {
        let f = f?;
        require(f.file_type()?.is_file(), "invalid Rust license file")?;
        fs::copy(f.path(), licenses.join("licenses").join(f.file_name()))?;
    }
    write_dependencies(source, distribution, &licenses)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize_repeats_and_proc_macros() {
        let tree = "local v1.2.3 (workspace)\na v1.0.0\na v1.0.0 (*)\nb v2.4.0 (proc-macro)";
        assert_eq!(
            cargo_packages(tree).unwrap(),
            BTreeSet::from(["a v1.0.0".to_owned(), "b v2.4.0".to_owned()])
        );
        assert!(cargo_packages("missing-version").is_err());
        assert!(cargo_packages("local v1.0.0 (workspace)").is_err());
        assert!(heading("LICENSE-other-bits"));
        assert!(heading("COPYRIGHT"));
        assert!(!heading("Cargo.toml"));
    }
}
