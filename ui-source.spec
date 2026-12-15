/// Source measurements for the UI release pipeline. Count whole maintained files and embedded
/// foreign code separately. The organization owns the cross-repository census.
package ui-source;
layer world;
use ui-release, ui-fixtures;

/// Prefer smaller non-Entaxis sources without trading one kind for another.
domain sources;

/// Per-file physical counts include blank lines and comments.
struct FileSize {
    path: String,
    lines: Int,
    bytes: Int,
}

/// The UI release workflow is handwritten. Every additional helper counts with it.
fn handwritten() -> List<FileSize> {
    map(
        filter(delivery(), |f| !endswith(f.path, ".spec")),
        |f| {path: f.path, lines: f.lines, bytes: f.bytes},
    )
}

/// Count a foreign literal once even when the kernel recognizes multiple languages.
fn embedded_lines() -> Int {
    let packages = ["ui-release", "ui-native", "ui-fixtures", "ui-source"];
    sum(
        map(
            packages,
            |book| {
                let sites = group_by(foreign_code(book), |site| [site.decl, site.path]);
                sum(map(sites, |site| first(site.rows).lines))
            },
        ),
    )
}

/// A missing checkout must not turn into a zero reading.
#[domain(sources)]
system Source {
    let files = handwritten();

    #[better(lower)]
    measure handwritten_files = len(let.files);

    #[better(lower)]
    measure handwritten_lines = sum(pluck(let.files, "lines"));

    #[better(lower)]
    measure embedded_foreign_lines = embedded_lines();

    scenario measured {
        expect {
            any(let.files, |f| f.path == ".github/workflows/ui.yml" && f.lines > 0);
            measures.handwritten_files > 0;
            measures.handwritten_lines > 0;
            measures.embedded_foreign_lines == 0;
        }
    }
}

/// Report the inputs alongside each total so the release owner can review changes.
query kpi {
    package ui-source
    | answer {
        let files = handwritten();
        {
            handwritten_files: len(files),
            handwritten_lines: sum(pluck(files, "lines")),
            embedded_foreign_lines: embedded_lines(),
            paths: files,
        }
    }
}

/// Keep the workflow, its helpers and the policy in scope. Generated runner inputs and release
/// assets are built outside these tracked paths.
data-input delivery {
    tree: {
        root: ".",
        tracked: true,
        files: [
            ".github/workflows/ui*.yml",
            ".github/workflows/ui*.yaml",
            ".github/actions/ui*/**",
            "tools/ui*",
            "tools/ui*/**",
            "ui-*",
            "ui-*/**",
        ],
    };
}
