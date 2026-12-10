# entaxis

The release repository: binary releases of `entaxis-systems` and what a release lays out beside
them (the owner, 2026-12-05: "the embedding ... should happen in the release repo where we
release the tooling. So core is just the language tooling").

## Layout

- `embedded/`: the published schemas the validators check written artifacts against (core
  `src/validators.rs`): the JSON Schema metaschemas (draft-07, 2019-09, 2020-12), the OpenAPI
  schemas (3.0, 3.1), the AsyncAPI schemas (2.6.0, 3.0.0) and the Kubernetes 1.31 subset, fetched
  2026-12-02 (sources and licences: the module doc of core `src/validators.rs`).
- `Taskfile.yml`: the release, from the checkouts beside this one (`../core`, `../systems`,
  `../ui`; `ENTAXIS_CORE`, `ENTAXIS_SYSTEMS`, `ENTAXIS_UI` name others), each at a commit:
  - `task binaries`: `entaxis-systems` and `entaxis-realize` of the core commit, the commit
    stamped (`ENTAXIS_BUILD_COMMIT`). A release build (`ENTAXIS_RELEASE_BUILD=1`, core 4d03596b)
    with `--remap-path-prefix=$HOME=/build`: it fails when a binary names a path under `$HOME`.
    RUSTFLAGS also holds `-Cllvm-args=-use-source-filename-for-promoted-locals`, the flag of
    core's `.cargo/config.toml` (which a build with RUSTFLAGS set does not read): core's
    `verification/perf/symbol-order.txt` names functions as that flag names them.
    The tree state core's `--version` prints comes from `SLOT_GIT_HEAD` and `SLOT_GIT_DIRTY`;
    `committed` has checked core is clean, so the task sets them to the core commit and `0`,
    and the stamp reads `clean` whichever directory the job runs from.
    Through slot the build runs on a node; bring the binaries back with
    `slot --fetch target/release/entaxis-systems --fetch target/release/entaxis-realize`.
  - `task check`: the gate; the binary is of the core commit as committed, and the catalog
    checks clean with it.
  - `task build`: `dist/entaxis-<version>-<target>/` and its `.tar.gz` with a `.sha256`. Every
    entry of the archive belongs to `0/0` (`tar --owner=0 --group=0 --numeric-owner`); the task
    fails on an archive that names a user or a group of the machine that packed it.
  - `task smoke`: `tools/smoke` on the Linux archive: unpacked where no checkout is beside it,
    it answers its version and help, a package that uses the standard library, the catalog,
    and a schema. It unpacks into `dist/smoke.*`, never `/tmp`, and removes it.
  - `task apple`: the `aarch64-apple-darwin` archive of the same commits (`task binaries
    TARGET=aarch64-apple-darwin`, then `task build` for it). The binaries are cross-built on
    Linux with zig (`ZIG_VERSION`; `tools/zig-cc`, `tools/zig-ar` as C compiler, archiver and
    linker; zig carries the libSystem stubs, so no Apple SDK is used). Rust's std links
    `-liconv`, which zig lacks; nothing in it is called, so an empty `libiconv.a` stands in.
    `tools/check-binaries` then holds each binary to Mach-O arm64, a code signature (zig signs
    ad hoc), libSystem as its only library, and no path under `$HOME`. The gate (`task check`)
    stays the Linux binary's: both are of one core commit. The build node has zig
    (`ZIG_VERSION`): through slot the cross-build runs there as the Linux build does, with
    this checkout synced beside core for `tools/zig-cc` and `tools/zig-ar`; bring the binaries
    back with `slot --fetch target/aarch64-apple-darwin/release/entaxis-systems --fetch
    target/aarch64-apple-darwin/release/entaxis-realize` (releases 0.3.0 and 0.4.0).
  - `task bot`: refuses unless the bot's installation token (`ghs_...`) and its askpass are in
    `$XDG_RUNTIME_DIR/entaxis-bot/`, this checkout commits as `entaxis-bot[bot]`, and every
    commit of this repository has the bot as author and committer. `task stage` and
    `task publish` run it first.
  - `task stage`: uploads TARGET's archive to the draft release `staging` (never public) and
    dispatches the `macos` workflow on it, as the bot.
  - `task publish`: tags this repository's commit `v<version>+core.<sha>.systems.<sha>`, pushes
    the tag and publishes the Linux and macOS archives, each with its `.sha256`, as the GitHub
    release of that tag with `notes/<version>.md` as its text, as the bot. It refuses a macOS
    archive of other commits.
  - `task publish-dev-tools DEV_TOOLS_ARCHIVE=<archive>`: publishes an archive of the developer
    tools (§ A release of the developer tools) as a GitHub release of its own, as the bot.
- `notes/dev-tools-<version>.md`: the announcement of a release of the developer tools, the text
  of its GitHub release; `task publish-dev-tools` refuses a version without its committed file.
- `notes/<version>.md`: the announcement of a release, the text of its GitHub release (the
  owner, 2026-12-06: "nice looking release announcements there with meaningful texts about what
  has changed, fixed, delivered as features"). One file per version, written before the
  release: a lead of what the release is, highlights, what is new, what is fixed, the measured
  figures, what a user of the release before has to change, the catalog, what is known and
  open, and how to install it. Every figure comes from the change report of the language
  (`CHANGES.md` of the language's repository), which stays private. `task publish` refuses a
  version without its committed file.
- `.github/workflows/macos.yml`: on a published release, on `workflow_dispatch` (a tag, or
  `staging`) and on a pull request that changes it or `tools/`: fetches the
  `aarch64-apple-darwin` archive of the release and, on a `macos-15` runner (arm64; `macos-14` is retired), checks its sha256,
  runs `tools/check-binaries` (with `codesign --verify`), `bin/entaxis-systems --help` and
  `tools/smoke`. It builds nothing and holds no secret: the sources stay private, the archive is
  what the release publishes.

## A release

```
bin/        entaxis-systems, entaxis-realize
systems/    specs/ (the zones pillars, std, domains, vendors, brands, examples), docs/gaps.yaml (its gap log, nothing else of docs/) of the systems commit
ui/         page/ (the live page), ui-kit/ (the web assets of ui-kit) of the ui commit
entaxis/    embedded/ of this repository's commit
release.json  version, target, tag and the commits of core, systems, ui and this repository
```

Core embeds nothing and finds each beside `bin/`: the library in `systems/`
(`loadsnap::stdlib_dir`), the page and the schemas in `ui/` and `entaxis/`
(`provided::release_root`). The layout mirrors the checkouts, so a path a package names to
another checkout (`../../../ui/ui-kit/` from `systems/specs/domains/`) holds in a release too.

## A release of the developer tools

The developer tools (language server, scenario debugger, MCP server, Claude Code plugin, VS Code
extension, Helix configuration) are released here too (the owner, 2026-12-07: "we make sure
those things are distributable via our releases repo (entaxis)"; first release 2026-12-08,
0.2.0 for entaxis 0.4.0). Their repository packs the archive (`tools/pack` of
`entaxis-dev-tools`, from a commit, with its smoke test `tools/smoke`); this repository only
publishes it:

- One archive for Linux and macOS, `entaxis-dev-tools-<version>.tar.gz` with its `.sha256`: no
  binary, the tools' own files under `entaxis-dev-tools/`, which a user unpacks into the
  directory of the entaxis release its `release.json` names (`entaxis`, `core`, `systems`). Its
  launchers take `../bin/entaxis-systems` and `../systems/specs` there and refuse a release of
  other commits.
- A GitHub release of its own, tag `dev-tools-v<version>+core.<sha>.systems.<sha>` on this
  repository's commit, title `entaxis-dev-tools <version> (for entaxis <entaxis version>)`,
  never marked latest (the latest release stays the language's). `task publish-dev-tools`
  refuses it unless the entaxis release it names is tagged here and its announcement is
  committed. The entaxis release's tag is found in either form, the Rust core's
  `v<version>+core.<sha>.systems.<sha>` or the Zig port's
  `v<version>+zigcore.<sha>.zigrealize.<sha>.systems.<sha>` (0.5.0 on); the developer tools'
  own tag keeps `core.<sha>`, the zigcore commit from 0.5.0 on.

## Rules

- No credential, no personal name, no source of the language in this repository: it is public.
- Every interaction with GitHub is the bot's, never a person's account (the owner, 2026-12-06:
  "ANY interaction must be with the bot token"): a commit, a tag, a push, a release, an asset,
  a workflow run, a pull request and its merge each show who made them. `gh` runs with the bot's
  token in `GH_TOKEN` and a `GH_CONFIG_DIR` that holds no account; a push goes to
  `https://github.com/entaxis/entaxis.git` with the bot's askpass and no credential helper, never
  over ssh with a person's key. `task stage` and `task publish` do both.
- A branch lands on `main` by a fast-forward the bot pushes. The merge button of a pull request
  writes the name of the account that pressed it into the merge commit.
- An archive names no user or group of the machine that packed it (`task build` checks).
- A release is built from commits only (`task committed`); `dist/` is not committed.
