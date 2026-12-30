//! The programs this tool releases, one row each. What holds for one row holds for every row: two
//! compilations with the same bytes, the search for private text, the reviewed notices, and the
//! check of the public commands on an unpacked archive.
use super::*;

pub(super) struct Program {
    /// Its word on the command line. The tag, the announcement and the commit in `release.json`
    /// have it too.
    pub key: &'static str,
    /// The archive and the title of the release.
    pub name: &'static str,
    pub title: &'static str,
    pub version: &'static str,
    /// What the announcement calls the commit of the source.
    pub part: &'static str,
    /// Where the source holds the Cargo workspace, and the manifest of the package in it.
    pub workspace: &'static str,
    pub manifest: &'static str,
    pub package: &'static str,
    pub binary: &'static str,
    /// The features of its public form, beside `--no-default-features`.
    pub features: &'static [&'static str],
    /// Whether this release ships the full developer CLI (`--features full`), which embeds
    /// generated-crate lock pins and compiler documentation references while still enforcing
    /// zero build-computer paths and zero private/consumer leaks.
    pub full_binary: bool,
    /// The variables that give a build its commit and whether the checkout had changes.
    pub stamp: [&'static str; 2],
    /// What `--version --json` says beside the version, the commit and `dirty`.
    pub says: &'static [&'static str],
    pub commands: &'static [&'static str],
    /// The guide and the example, by their place in the archive.
    pub files: &'static [(&'static str, &'static [u8])],
    /// The public repository whose files the program carries (`published`).
    pub carries: Option<&'static str>,
    /// The program of this table whose unpacked release the example needs beside this one.
    pub beside: Option<&'static str>,
    pub example: fn(&Unpacked) -> Result<()>,
    /// The digests of its notices, as reviewed.
    pub notices: &'static str,
}

/// An unpacked release, and the directory that holds the one it needs.
pub(super) struct Unpacked<'a> {
    pub program: &'static Program,
    pub dir: &'a Path,
    pub near: &'a Path,
}

pub(super) static PROGRAMS: [Program; 2] = [
    Program {
        key: "spec",
        name: "entaxis-spec",
        title: "Entaxis Spec",
        version: "0.4.11",
        part: "compiler",
        workspace: ".",
        manifest: "crates/cli/Cargo.toml",
        package: "spec-cli",
        binary: "spec",
        features: &["full"],
        full_binary: true,
        stamp: ["SPEC_COMMIT", "SPEC_DIRTY"],
        says: &["std"],
        commands: &[
            "check",
            "fmt",
            "tokens",
            "builtins",
            "model",
            "observe",
            "plan",
            "sim",
            "derive",
            "check-model",
            "explore",
            "repl",
            "tui",
            "build",
            "routes",
            "conformance",
            "create",
            "run",
            "test",
            "measure",
            "install",
            "std",
            "upgrade",
            "read",
            "bench",
        ],
        files: &[
            (
                "README.md",
                include_bytes!("../../../archive/spec/README.md"),
            ),
            (
                "examples/seats.spec",
                include_bytes!("../../../archive/spec/seats.spec"),
            ),
        ],
        carries: None,
        beside: None,
        example: verify::seats,
        notices: include_str!("../notices/spec.sha256"),
    },
    Program {
        key: "spec-ui",
        name: "entaxis-spec-ui",
        title: "Entaxis Spec UI",
        version: "0.1.0",
        part: "writer",
        workspace: "writers",
        manifest: "writers/spec-ui/Cargo.toml",
        package: "spec-ui",
        binary: "spec-ui",
        features: &[],
        full_binary: false,
        stamp: ["ENTAXIS_UI_COMMIT", "ENTAXIS_UI_DIRTY"],
        says: &["spec"],
        commands: &["source"],
        files: &[
            (
                "README.md",
                include_bytes!("../../../archive/spec-ui/README.md"),
            ),
            (
                "examples/shelf/.spec",
                include_bytes!("../../../archive/spec-ui/shelf/.spec"),
            ),
            (
                "examples/shelf/page.spec",
                include_bytes!("../../../archive/spec-ui/shelf/page.spec"),
            ),
            (
                "examples/shelf/screens/Shelf.jsx",
                include_bytes!("../../../archive/spec-ui/shelf/screens/Shelf.jsx"),
            ),
        ],
        carries: Some("entaxis/entaxis-ui"),
        beside: Some("spec"),
        example: verify::shelf,
        notices: include_str!("../notices/spec-ui.sha256"),
    },
];

pub(super) fn find(key: &str) -> Result<&'static Program> {
    PROGRAMS.iter().find(|p| p.key == key).ok_or_else(|| {
        let keys: Vec<&str> = PROGRAMS.iter().map(|p| p.key).collect();
        format!("no program {key}: this tool releases {}", keys.join(", ")).into()
    })
}

impl Program {
    /// The arguments that choose the public form for Cargo and cargo-about.
    pub fn form(&self) -> Vec<String> {
        let mut args = vec!["--no-default-features".to_owned()];
        for feature in self.features {
            args.extend(["--features".to_owned(), (*feature).to_owned()]);
        }
        args
    }

    /// The name of the archive and of its directory.
    pub fn archive(&self) -> String {
        format!("{}-{}-{TARGET}", self.name, self.version)
    }

    pub fn tag(&self) -> String {
        format!("{}-v{}", self.key, self.version)
    }

    pub fn announcement(&self) -> String {
        format!("notes/{}-{}.md", self.key, self.version)
    }

    pub fn release(&self, commit: &str, distribution: &str, binary: &[u8], crates: u64) -> Value {
        json!({
            "name":self.name,"version":self.version,"target":TARGET,
            "tag":self.tag(),self.key:commit,"distribution":distribution,
            "commands":self.commands,"license":"Apache-2.0",
            "binary_sha256":hex(binary),"third_party_crates":crates
        })
    }
}

impl Unpacked<'_> {
    pub fn binary(&self) -> PathBuf {
        self.dir.join("bin").join(self.program.binary)
    }

    /// Write the guide and the example to `dir`.
    pub fn write_files(&self, dir: &Path) -> Result<()> {
        for (name, bytes) in self.program.files {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().ok_or("invalid path")?)?;
            fs::write(path, bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_program_is_found_by_its_word_and_no_two_share_a_tag_or_an_archive() {
        let named = |f: fn(&Program) -> String| -> BTreeSet<String> {
            PROGRAMS.iter().map(|p| f(find(p.key).unwrap())).collect()
        };
        for names in [
            named(Program::archive),
            named(Program::tag),
            named(Program::announcement),
        ] {
            assert_eq!(names.len(), PROGRAMS.len(), "{names:?}");
        }
        let error = find("ui").err().unwrap().to_string();
        assert!(error.contains("spec, spec-ui"), "{error}");
        for program in &PROGRAMS {
            program.beside.map(find).transpose().unwrap();
        }
    }
}
