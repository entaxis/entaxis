//! The files a program carries from a public repository. Their text is public already, so the
//! search for private text leaves them out and the release prints their names. What is public is
//! what GitHub gives without a credential at the commit the release names, by git's blob ids: a
//! checkout proves nothing, and a commit that is not there stops the release.
use super::*;
use std::collections::HashMap;

/// A shorter file stays in the search: its bytes can stand in a program by chance.
const LEAST: usize = 64;

pub(super) struct File {
    pub path: String,
    pub blob: String,
    pub bytes: Vec<u8>,
}

/// Git without the settings of a person or a computer: no credential, no other address.
fn git(store: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .current_dir(store)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS");
    command
}

/// Every file of `commit` as `address` gives it, taken into the directory `store`. Git computes
/// the id of each object it takes.
pub(super) fn files(store: &Path, address: &str, commit: &str) -> Result<Vec<File>> {
    require(valid_commit(commit), "expected a complete commit ID")?;
    if store.exists() {
        fs::remove_dir_all(store)?;
    }
    fs::create_dir_all(store)?;
    execute(git(store).args(["init", "--quiet", "--bare"]))?;
    execute(git(store).args([
        "fetch",
        "--quiet",
        "--no-tags",
        "--depth=1",
        address,
        commit,
    ]))
    .map_err(|e| format!("the commit {commit} is not public at {address}: {e}"))?;
    let tree = String::from_utf8(execute(git(store).args(["ls-tree", "-r", "-z", commit]))?)?;
    let rows: Vec<(&str, &str)> = tree
        .split_terminator('\0')
        .filter_map(|row| {
            let (about, path) = row.split_once('\t')?;
            Some((about.split_once(" blob ")?.1, path))
        })
        .collect();
    require(!rows.is_empty(), "the public commit holds no file")?;
    let asked = store.join("asked");
    fs::write(
        &asked,
        rows.iter()
            .map(|(blob, _)| format!("{blob}\n"))
            .collect::<String>(),
    )?;
    let answer = execute(
        git(store)
            .args(["cat-file", "--batch"])
            .stdin(fs::File::open(&asked)?),
    )?;
    let mut rest = answer.as_slice();
    let mut files = Vec::new();
    for (blob, path) in rows {
        let end = rest.iter().position(|b| *b == b'\n').ok_or("no object")?;
        let head = std::str::from_utf8(&rest[..end])?;
        let size: usize = head
            .strip_prefix(blob)
            .and_then(|h| h.strip_prefix(" blob "))
            .ok_or("an object git does not hold")?
            .parse()?;
        let bytes = rest
            .get(end + 1..end + 1 + size)
            .ok_or("a truncated object")?;
        rest = &rest[end + size + 2..];
        files.push(File {
            path: path.to_owned(),
            blob: blob.to_owned(),
            bytes: bytes.to_vec(),
        });
    }
    fs::remove_dir_all(store)?;
    Ok(files)
}

/// `data` without each whole file of `files`, and the files it held.
pub(super) fn without<'a>(data: &[u8], files: &'a [File]) -> (Vec<u8>, Vec<&'a File>) {
    let mut starts: HashMap<&[u8], Vec<usize>> = HashMap::new();
    for (i, file) in files.iter().enumerate() {
        if let Some(start) = file.bytes.get(..LEAST) {
            starts.entry(start).or_default().push(i);
        }
    }
    let mut rest = Vec::with_capacity(data.len());
    let mut held = BTreeSet::new();
    let mut at = 0;
    while at < data.len() {
        let longest = data
            .get(at..at + LEAST)
            .and_then(|start| starts.get(start))
            .into_iter()
            .flatten()
            .filter(|i| data[at..].starts_with(&files[**i].bytes))
            .max_by_key(|i| files[**i].bytes.len());
        if let Some(i) = longest {
            held.insert(*i);
            rest.push(0);
            at += files[*i].bytes.len();
        } else {
            rest.push(data[at]);
            at += 1;
        }
    }
    (rest, held.into_iter().map(|i| &files[i]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> File {
        File {
            path: path.to_owned(),
            blob: String::new(),
            bytes: text.as_bytes().to_vec(),
        }
    }

    #[test]
    fn a_whole_public_file_is_left_out_and_everything_else_is_searched() {
        let text = "a public file that says why it is built like this (D12), in its own words\n";
        let files = [
            file("long.spec", &format!("{text}and more of it, (D13)\n")),
            file("short.spec", "(D14), as decided\n"),
            file("public.spec", text),
        ];
        let search = |parts: &[&str]| {
            let (rest, held) = without(parts.concat().as_bytes(), &files);
            let names: Vec<&str> = held.iter().map(|f| f.path.as_str()).collect();
            (names.join(" "), private::find(&rest).is_some())
        };
        let (public, long) = (text, std::str::from_utf8(&files[0].bytes).unwrap());
        for (parts, names, finding) in [
            (vec!["\0", public, "\0"], "public.spec", false),
            (vec![public, long, public], "long.spec public.spec", false),
            (vec![public, "not decided yet (D15)"], "public.spec", true),
            (vec![&public[1..]], "", true),
            (vec![&public.replace("own", "new")], "", true),
            (vec!["(D14), as decided\n"], "", true),
        ] {
            assert_eq!(search(&parts), (names.to_owned(), finding), "{parts:?}");
        }
    }

    /// A repository on this computer stands for GitHub.
    #[test]
    fn a_file_is_public_as_the_commit_holds_it_and_a_commit_elsewhere_is_refused() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/public-repository");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("kit")).unwrap();
        let run = |args: &[&str]| {
            line(
                git(&base)
                    .args(["-c", "user.name=a", "-c", "user.email=a@a"])
                    .args(args),
            )
            .unwrap()
        };
        fs::write(base.join("kit/Badge.jsx"), "one\n\ntext").unwrap();
        fs::write(base.join("empty"), "").unwrap();
        run(&["init", "--quiet"]);
        run(&["add", "."]);
        run(&["commit", "--quiet", "-m", "first"]);
        let commit = run(&["rev-parse", "HEAD"]);
        fs::write(base.join("kit/Badge.jsx"), "changed in the checkout").unwrap();
        let address = base.to_str().unwrap();
        let store = base.with_extension("store");
        let files = files(&store, address, &commit).unwrap();
        let found: Vec<(&str, &[u8])> = files
            .iter()
            .map(|f| (f.path.as_str(), f.bytes.as_slice()))
            .collect();
        assert_eq!(
            found,
            [("empty", b"".as_slice()), ("kit/Badge.jsx", b"one\n\ntext")]
        );
        assert_eq!(files[1].blob, run(&["rev-parse", "HEAD:kit/Badge.jsx"]));
        let error = super::files(&store, address, &"a".repeat(40))
            .err()
            .unwrap();
        assert!(error.to_string().contains("is not public"), "{error}");
    }
}
