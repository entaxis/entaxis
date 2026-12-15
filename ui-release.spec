/// Native checks for an Entaxis UI release. The fetch job uses a verified runtime before extracting
/// any executable from the candidate. A refused query emits no usable plan.
package ui-release;
layer world;

/// Archive selection, installation and observable browser behavior.
domain verification;

/// Public release coordinates used by the download job.
struct Asset {
    id: Int,
    name: String,
}

/// Select a runner and require a native executable for its processor.
struct Platform {
    runner: String,
    target: String,
    cpu: String,
}

/// An installed add-on identifies the runtime by its exact tag and byte digest.
struct Addon {
    version: String,
    target: String,
    ui: String,
    tag: String,
    entaxis: String,
    runtime_tag: String,
    runtime_sha256: String,
    planner: String,
}

/// Browser support accumulates at UI 0.4, 0.5 and 0.6 independently of the runtime.
struct Checks {
    keyboard: Bool,
    shelf: Bool,
    books: Bool,
}

/// Each native job receives only the runtime paired with its own UI archive.
struct Install {
    runner: String,
    target: String,
    cpu: String,
    codesign: Bool,
    archive: String,
    runtime: String,
    tag: String,
    digest: String,
    checks: Checks,
}

/// GitHub expands this value into the four required jobs.
struct Matrix {
    include: List<Install>,
}

/// The four native targets in the distribution.
fn platforms() -> List<Platform> {
    [
        {runner: "ubuntu-24.04", target: "x86_64-unknown-linux-gnu", cpu: "x86_64"},
        {runner: "ubuntu-24.04-arm", target: "aarch64-unknown-linux-gnu", cpu: "aarch64"},
        {runner: "macos-15-intel", target: "x86_64-apple-darwin", cpu: "x86_64"},
        {runner: "macos-15", target: "aarch64-apple-darwin", cpu: "arm64"},
    ]
}

/// Only Apple runners need the signature and process translation probes.
fn apple(p: Platform) -> Bool {
    endswith(p.target, "-apple-darwin")
}

/// uname -sm identifies the running process. On an Intel Mac the translation key can be absent. A
/// translated x86 process on Apple silicon reports 1 and must not validate the Intel build.
fn native_host(target: String, readings: List<String>) -> Bool {
    any(
        platforms(),
        |p| p.target == target
            && (if apple(p) {
                let host = "Darwin " + p.cpu;
                readings == [host] || readings == [host, "0"]
            } else {
                readings == ["Linux " + p.cpu]
            }),
    )
}

examples native_host {
    case("x86_64-unknown-linux-gnu", ["Linux x86_64"]) => true;
    case("aarch64-unknown-linux-gnu", ["Linux aarch64"]) => true;
    case("x86_64-apple-darwin", ["Darwin x86_64"]) => true;
    case("aarch64-apple-darwin", ["Darwin arm64", "0"]) => true;
    case("x86_64-apple-darwin", ["Darwin x86_64", "1"]) => false;
    case("aarch64-apple-darwin", ["Darwin x86_64", "0"]) => false;
    case("x86_64-unknown-linux-gnu", ["Darwin x86_64"]) => false;
    case("aarch64-unknown-linux-gnu", ["Linux x86_64"]) => false;
    case("x86_64-apple-darwin", ["Darwin x86_64", "unknown"]) => false;
    case("unknown", []) => false;
}

/// Permit only canonical numeric release tags.
fn version(v: String) -> Bool {
    matches_regex(v, "^(0|[1-9][0-9]*)[.](0|[1-9][0-9]*)[.](0|[1-9][0-9]*)$")
}

/// Extract the add-on version independently of the language version.
fn addon(tag: String) -> String? {
    let pair = split(tag, "+entaxis.");
    let ui = slice(first(pair), 4, len(first(pair)));
    if len(pair) == 2 && startswith(tag, "ui-v") && version(ui) && version(pair[1]) {
        ui
    } else {
        null
    }
}

examples addon {
    case("v") => null;
    case("release") => null;
    case("ui-v0.6.0+entaxis.0.7.3") => "0.6.0";
    case("ui-v0.06.0+entaxis.0.7.3") => null;
    case("ui-v0.6.0+entaxis.0.7.3-dev") => null;
    case("ui-v0.6.0+entaxis.0.7.3+entaxis.0.7.3") => null;
}

/// Download locations always come from the supported target set.
fn archive(v: String, p: Platform) -> String {
    "entaxis-ui-" + v + "-" + p.target + ".tar.gz"
}

/// Entaxis accepts underscores in names of query inputs.
fn input_name(p: Platform) -> String {
    replace(p.target, "-", "_")
}

/// Compute the set independently of any filenames from GitHub.
fn filenames(v: String) -> List<String> {
    flatten(map(platforms(), |p| { let file = archive(v, p); [file, file + ".sha256"] }))
}

/// Require all eight identities once before handing any filenames to the transport.
fn downloads(tag: String, assets: List<Asset>) -> String? {
    let v = addon(tag);
    if v != null && sorted(pluck(assets, "name")) == sorted(filenames(v))
        && all(assets, |a| a.id > 0 && len(filter(assets, |other| other.id == a.id)) == 1) {
        let ids = from_entries(map(assets, |a| [a.name, str(a.id)]));
        join_with(
            map(
                platforms(),
                |p| {
                    let file = archive(v, p);
                    join_with([ids[file], ids[file + ".sha256"], file, input_name(p)], " ")
                },
            ),
            "\n",
        )
    } else {
        null
    }
}

/// A later minor or major inherits each earlier check.
fn checks(v: String) -> Checks {
    let parts = split(v, ".");
    let major = parse_number(parts[0]);
    let minor = parse_number(parts[1]);
    {
        keyboard: major > 0 || minor >= 4,
        shelf: major > 0 || minor >= 5,
        books: major > 0 || minor >= 6,
    }
}

examples checks {
    case("0.3.0") => {keyboard: false, shelf: false, books: false};
    case("0.4.0") => {keyboard: true, shelf: false, books: false};
    case("0.5.1") => {keyboard: true, shelf: true, books: false};
    case("0.6.0") => {keyboard: true, shelf: true, books: true};
    case("0.10.0") => {keyboard: true, shelf: true, books: true};
    case("1.0.0") => {keyboard: true, shelf: true, books: true};
}

/// The filename establishes the expected target, independently of the manifest.
fn matches_install(tag: String, target: String, a: Addon) -> Bool {
    a.target == target && a.tag == tag && a.tag == "ui-v" + a.version + "+entaxis." + a.entaxis
        && matches_regex(a.ui, "^[0-9a-f]{40}$")
        && startswith(a.runtime_tag, "v" + a.entaxis + "+")
        && matches_regex(
            a.runtime_tag,
            "^v[0-9.]+[+]zigcore[.][0-9a-f]{8}[.]zigrealize[.][0-9a-f]{8}[.]systems[.][0-9a-f]{\
                8}$",
        )
        && matches_regex(a.runtime_sha256, "^[0-9a-f]{64}$")
        && a.planner
            == (if target == "x86_64-unknown-linux-gnu" { "machine-sys" } else { "spec" })
}

/// Refuse a mixed source revision, runtime or target before scheduling any native checks.
fn matrix(tag: String, manifests: Map<String, Addon>) -> Matrix? {
    let v = addon(tag);
    let targets = platforms();
    let first = manifests[targets[0].target];
    if v != null && len(manifests) == len(targets) && all(
        targets,
        |p| {
            let a = manifests[p.target];
            matches_install(tag, p.target, a) && a.ui == first.ui
                && a.runtime_tag == first.runtime_tag
        },
    ) {
        {
            include: map(
                targets,
                |p| {
                    let a = manifests[p.target];
                    {
                        runner: p.runner,
                        target: p.target,
                        cpu: p.cpu,
                        codesign: apple(p),
                        archive: archive(v, p),
                        runtime: "entaxis-" + a.entaxis + "-" + p.target + ".tar.gz",
                        tag: a.runtime_tag,
                        digest: a.runtime_sha256,
                        checks: checks(v),
                    }
                },
            ),
        }
    } else {
        null
    }
}

/// Exercise the download and runner decisions before contacting the candidate.
#[domain(verification)]
system Selection {
    let tag = "ui-v0.10.0+entaxis.0.7.3";
    let files = filenames("0.10.0");
    let assets = map(range(len(let.files)), |i| {id: i + 1, name: let.files[i]});
    let manifests = from_entries(
        map(
            platforms(),
            |p| [
                p.target,
                {
                    version: "0.10.0",
                    tag: let.tag,
                    target: p.target,
                    ui: "0123456789abcdef0123456789abcdef01234567",
                    entaxis: "0.7.3",
                    runtime_tag: "v0.7.3+zigcore.12345678.zigrealize.12345678.systems.12345678",
                    runtime_sha256: split(sha256(p.target), ":")[1],
                    planner: if p.target == "x86_64-unknown-linux-gnu" {
                        "machine-sys"
                    } else {
                        "spec"
                    },
                },
            ],
        ),
    );
    let arch = first(platforms()).target;

    scenario paired-files {
        expect {
            len(split(downloads(let.tag, let.assets), "\n")) == 4;
            downloads("invalid", let.assets) == null;
            downloads(let.tag, slice(let.assets, 1, 8)) == null;
            downloads(let.tag, map(let.assets, |a| put(a, "id", 1))) == null;
            downloads(let.tag, let.assets + [{id: 20, name: "extra"}]) == null;
        }
    }

    scenario one-edition {
        expect {
            len(matrix(let.tag, let.manifests).include) == 4;
            all(matrix(let.tag, let.manifests).include, |job| job.checks.books);
            pluck(matrix(let.tag, let.manifests).include, "codesign")
                == [false, false, true, true];
            matrix(let.tag, put(let.manifests, let.arch, let.manifests[platforms()[1].target]))
                == null;
            matrix(
                let.tag,
                put(
                    let.manifests,
                    let.arch,
                    put(let.manifests[let.arch], "ui", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                ),
            )
                == null;
            matrix(
                let.tag,
                put(
                    let.manifests,
                    let.arch,
                    put(let.manifests[let.arch], "runtime_sha256", "invalid"),
                ),
            )
                == null;
        }
    }
}

/// Check the host observations before running any add-on command.
query host {
    package ui-release
    | answer native_host(args.target, inputs.readings)
}

/// Only the selected release from the paginated GitHub API supplies asset IDs.
query downloads {
    package ui-release
    | answer {
        let results = filter(flatten(inputs.pages), |r| r.tag_name == args.tag);
        if len(results) == 1 {
            downloads(
                args.tag,
                map(first(results).assets, |a| ui-release::Asset {id: a.id, name: a.name}),
            )
        } else {
            null
        }
    }
}

/// The transport uses the target as the input name with dashes replaced by underscores.
query matrix {
    package ui-release
    | answer matrix(
        args.tag,
        from_entries(
            map(platforms(), |p| [p.target, record_of("ui-release/Addon", inputs[input_name(p)])]),
        ),
    )
}
