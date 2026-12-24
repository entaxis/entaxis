# entaxis

Read the rules of the organization to the end before you work: `docs/rules/agent-rules.md` of the
private repository https://github.com/entaxis/org, whose checkout stands beside this one as `org`. They
bind every session and every sub-agent here, and a brief to a sub-agent starts with
`docs/rules/wave-brief.md` of the same place.

The release repository: binary releases of `entaxis-systems` and what a release lays out beside
them (the owner, 2026-12-05: "the embedding ... should happen in the release repo where we
release the tooling. So core is just the language tooling").

## Layout

- `archive/README.md`: the README every archive carries, its `README.md`. A release passes it to
  entaxis-realize's `tools/release/release` as `--readme <this checkout>/archive/README.md`
  (§ A release); the script's default, this checkout's `README.md`, is the repository's page,
  not the archive's. Releases 0.5.0 to 0.6.2 carried a README written for each release and
  committed nowhere. The text names no version: `release.json` and `--version` say it, so the
  file does not go stale with a release. The release's leak scan reads it as every other file:
  no path under a home directory, no `~/` directory, no name.
- `README.md`: the repository's page: the targets, the install, the developer tools, with
  placeholders where a version would go stale. Its table of archives and its install steps are
  those of `archive/README.md`: a change to one is made to both. Each target a release publishes
  is a row of both tables; a new target adds its row to both in the change that adds it to the
  release (the Intel Mac archive, `x86_64-apple-darwin`, the owner's decision D2 A of 2026-12-12;
  the arm64 Linux archive, `aarch64-unknown-linux-gnu`, lane L19 of 2026-12-13).
- `embedded/`: the published schemas the validators check written artifacts against (core
  `src/validators.rs`): the JSON Schema metaschemas (draft-07, 2019-09, 2020-12), the OpenAPI
  schemas (3.0, 3.1), the AsyncAPI schemas (2.6.0, 3.0.0) and the Kubernetes 1.31 subset, fetched
  2026-12-02 (sources and licences: the module doc of core `src/validators.rs`). Releases 0.4.0
  and earlier packed this directory as `entaxis/embedded/`. From 0.5.0 `tools/release/release`
  takes the archive's `entaxis/embedded/` from entaxis-realize's `data/validate/`, whose files
  the binaries embed; they are the same 24 files (`diff -r` against the 0.6.2 archive: no
  difference).
- `notes/<version>.md`: the announcement of a release, the text of its GitHub release (the
  owner, 2026-12-06: "nice looking release announcements there with meaningful texts about what
  has changed, fixed, delivered as features"). One file per version, written before the
  release: a lead of what the release is, highlights, what is new, what is fixed, the measured
  figures, what a user of the release before has to change, the catalog, what is known and
  open, and how to install it, and the `sha256` line of every archive. Every figure comes from
  the change report of the language (`CHANGES.md` of the language's repository), which stays
  private. It is the only change of the release commit (§ A release).
- `notes/dev-tools-<version>.md`: the announcement of a release of the developer tools, the text
  of its GitHub release; `task publish-dev-tools` refuses a version without its committed file.
- `third-party/README.md`: the third-party parts that the `THIRD-PARTY-NOTICES` of the released archives
  leave out, by release, with their licence texts (`licenses/`) and the source of the translation from
  the GNU C Library as the releases were built from it (`elementary-functions/libm/`, unchanged: do not
  format or edit these files). A release that holds these functions names them in its own notices.
- `tools/check-binaries`: the static checks of a macOS binary (a Mach-O executable of the
  target's processor, arm64 or x86_64; a code signature; libSystem alone; no raw system call,
  `svc` on arm64, `syscall` or `sysenter` on x86_64; on x86_64 no import of a function with
  32-bit inode numbers, whose `$INODE64` name is the one to call; no path under `$HOME`), and of
  a Linux binary (an ELF64 file of the target's machine, static; on aarch64 every system call
  instruction `svc #0` and no instruction beyond ARMv8.0-A: no LSE atomic, CRC32,
  cryptography-extension or SVE instruction). `tools/release/release --target
  aarch64-apple-darwin`, `x86_64-apple-darwin` and `aarch64-unknown-linux-gnu` run it from
  `--release-repo`, and the `macos` and `linux-arm64` workflows on each runner.
- `tools/smoke`: an archive unpacked with no checkout beside it answers its version and help, a
  package that uses the standard library, the catalog, and a schema. The `macos` and
  `linux-arm64` workflows run it on the macOS and the arm64 Linux archives;
  `tools/release/release` smokes the Linux archives with its own copy of the same steps (the
  arm64 one under `qemu-aarch64`, without the catalog's test).
- `tools/zig-cc`, `tools/zig-ar`: the cargo cross-build of releases 0.3.0 and 0.4.0 only.
- `.github/workflows/macos.yml`: on a published runtime release, on `workflow_dispatch` (a tag, the
  draft of a release by its tag, or `staging`) and on a pull request that changes it or
  `tools/`: two jobs, one per macOS archive of the release, neither stopping the other.
  The single cross-platform developer tools archive has its own smoke test before publication.
  `aarch64-apple-darwin` runs on a `macos-15` runner (arm64; `macos-14` is retired),
  `x86_64-apple-darwin` on a `macos-15-intel` runner (x86-64; GitHub deprecates its macOS 15
  images from 2027-08-02 and retires them 2027-11-29, both jobs then move to `macos-26` and
  `macos-26-intel`; after GitHub's last Intel image, an Intel Mac of the owner's). Each first
  requires the runner's processor to be its target's (`uname -m`) and not translated by Rosetta
  2 (`sysctl.proc_translated`), then checks the archive's sha256, runs `tools/check-binaries`
  (with `codesign --verify`), `bin/entaxis-systems --help` and `tools/smoke`. A release without
  an archive of a target fails that target's job and names it. It builds nothing and holds no
  secret: the sources stay private, the archive is what the release publishes.
- `.github/workflows/linux-arm64.yml`: on the same events as `macos.yml` (a pull request that
  changes it or `tools/`), one job for the `aarch64-unknown-linux-gnu` archive on GitHub's
  standard arm64 runner `ubuntu-24.04-arm` (free on a public repository; the labels
  `ubuntu-22.04-arm` and `ubuntu-26.04-arm` exist too). It first requires `uname -s` Linux and
  `uname -m` aarch64 and prints the page size, then checks the sha256, runs
  `tools/check-binaries`, `bin/entaxis-systems --help` and `tools/smoke`. A release without that
  archive fails the job and names it. It builds nothing and holds no secret.
- `Taskfile.yml`: in use from 0.5.0 on are `task bot` and `task publish-dev-tools` alone. Every
  other task is the path of releases 0.4.0 and earlier (§ Releases 0.4.0 and earlier); none of
  them builds a release of the Zig port. The file's variables read the checkouts beside this one
  named `core`, `systems` and `ui` for every task. In an isolated worktree set
  `ENTAXIS_CORE`, `ENTAXIS_SYSTEMS` and `ENTAXIS_UI` to their respective checkouts.
  - `task bot`: refuses unless the bot's installation token (`ghs_...`) and its askpass are in
    `$XDG_RUNTIME_DIR/entaxis-bot/`, this checkout commits as `entaxis-bot[bot]`, and every
    commit of this repository has the bot as author and committer. `task publish-dev-tools`,
    `task stage` and `task publish` run it first.
  - `task publish-dev-tools DEV_TOOLS_ARCHIVE=<archive>`: publishes an archive of the developer
    tools (§ A release of the developer tools) as a GitHub release of its own, as the bot.

## A release

From 0.5.0 a release is the Zig port's: built in entaxis-realize by `tools/release/release` (its
build makes both binaries and sees entaxis-core as `deps/zigcore`) and published from this
repository by the bot. Tag: `v<version>+zigcore.<sha>.zigrealize.<sha>.systems.<sha>`, each sha
the first 8 hex digits of the entaxis-core, entaxis-realize and systems commit. Releases 0.5.0
to 0.6.2 were made in these steps with two archives, 0.6.3 with three (the Intel Mac archive
`x86_64-apple-darwin` added, the owner's decision D2 A, 2026-12-12); the next release has four,
the arm64 Linux archive `aarch64-unknown-linux-gnu` added (lane L19, 2026-12-13).

1. The archives. In an entaxis-realize tree of the release commit whose `deps/zigcore` links to
   an entaxis-core tree of its commit, once per target (`x86_64-unknown-linux-gnu`,
   `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`), into the same
   `<dir>`:

   ```
   tools/release/release --version <version> --target <target> --out <dir> \
     --zigcore-commit <sha> --zigrealize-commit <sha> --systems <sha> --ui <sha> \
     --license <entaxis-core tree>/LICENSE --names <names list> \
     --readme <this checkout>/archive/README.md \
     --release-repo <this checkout> --release-commit <this repository's main>
   ```

   It builds both binaries with zig 0.16.0 through slot and checks them (Linux: an ELF64 file of
   the target's machine, static, each `--version` names the version and both commits, `features`
   the reference; arm64 Linux also `tools/check-binaries`, and its runs under `qemu-aarch64`,
   which a release of that target on an x86-64 host needs; macOS: statically, with
   `tools/check-binaries` of `--release-repo`, and no raw system call; x86_64 macOS also no
   32-bit-inode function). It lays out the archive below, scans every file
   for a path under the home directory, a `~/` directory and each line of the names list (kept
   outside every repository; a release refuses to go without it), packs
   `entaxis-<version>-<target>.tar.gz` (every entry `0/0`) with its `.sha256`, smokes the Linux
   archives unpacked with no checkout beside them (the arm64 one under `qemu-aarch64`, without the
   catalog's test), and prints the tag, a line per archive of the four in `<dir>`
   (present with its tag, or missing) and the publication commands.
   It publishes nothing. Give `--readme` and `--systems`: their defaults are this checkout's
   `README.md` and an old catalog commit.
2. The native smoke. A macOS binary does not run on Linux, and an arm64 Linux binary runs here
   only under an emulator: the bot creates the release's own draft, named by its tag and holding
   the four archives with their `.sha256`, and dispatches the `macos` and the `linux-arm64`
   workflows on it (`gh workflow run macos.yml -R entaxis/entaxis -f release=<tag>`, then the
   same with `linux-arm64.yml`): the three jobs pass before step 4, `aarch64-apple-darwin` on
   `macos-15`, `x86_64-apple-darwin` on `macos-15-intel` and `aarch64-unknown-linux-gnu` on
   `ubuntu-24.04-arm`. The draft was `staging` up to 0.6.1 (the workflow refuses two archives of
   one target, so the one there before is deleted first) and the release's own draft from 0.6.2
   on. A pull request that changes `tools/` runs both workflows on `staging` (one that changes a
   workflow, that workflow), which then holds one archive of each macOS target and one arm64
   Linux archive.
3. The announcement. `notes/<version>.md` holds the `sha256` lines of step 1, so it is written
   after the archives and committed by the bot as the only change of the release commit, on the
   commit `--release-commit` named. Every archive's `release.json` `release` thus names the
   release commit's parent.
4. Publication, on the owner's word, as the bot (§ Rules): the release commit pushed to `main`,
   an annotated tag on it, pushed; then the GitHub release of the tag, titled `entaxis
   <version>`, with `notes/<version>.md` as its text, every archive with its `.sha256`, the
   release commit as its target, marked latest (`gh release create '<tag>' <archives>
   --title 'entaxis <version>' --notes-file notes/<version>.md --target <release commit>
   --verify-tag`, or the draft of step 2 published with `draft=false`, `make_latest=true`). The
   archives, each followed by its `.sha256`: `x86_64-unknown-linux-gnu`,
   `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-apple-darwin`. A release goes
   with the four or not at all: not while an archive is missing, a `release.json` names another
   tag or other commits than the others, a `.sha256` does not verify, or a job of step 2 is not
   green. The `macos` and `linux-arm64` workflows then smoke the published macOS and arm64 Linux
   archives.
5. After publication, follow the tutorial repository's release steps. Pin
   the published tag and Linux x86-64 checksum, record both container
   sessions, rebuild the browser example and run `task check`. Verify
   the published pages. Document the compatible editor pair separately
   when the latest developer tools require an earlier runtime.

The archive:

```
bin/                 entaxis-systems, entaxis-realize (static on Linux; libSystem alone on macOS)
systems/             specs/ and docs/gaps.yaml of the systems commit, entaxis.library.yaml (the library's version)
ui/                  page/ (the live page), ui-kit/ (its web assets) of the ui commit
entaxis/embedded/    the 24 published schemas, from entaxis-realize's data/validate/ (the binaries embed them)
docs/reference/      entaxis-core's docs/reference/ of the commit built: the end-user reference
docs/format.md       the numbered reference chapters in order
docs/gaps.yaml       the runtime gap log, with entries under docs/gaps/
lib/entaxis_systems.wasm  the browser interpreter
README.md            archive/README.md of this repository (--readme)
LICENSE              --license
THIRD-PARTY-NOTICES  every third-party part of the binaries, with its licence text
release.json         version, target, tag, core (the entaxis-core commit), zigrealize, reference (the Rust core the port follows), systems, ui, release (--release-commit), docs
```

The binaries find the library in `systems/` and the live page in `ui/` beside `bin/`
(`ENTAXIS_STDLIB` and `ENTAXIS_UI_DIR` name others). The archive keeps the checkout layout so packages
in `systems/specs/domains/` can find `ui/ui-kit/` from the root of the same release.

## Releases 0.4.0 and earlier

Releases 0.2.0 to 0.4.0 were built from the Rust core with cargo by `Taskfile.yml`, from the
checkouts beside this one, each at a commit, and tagged `v<version>+core.<sha>.systems.<sha>`.
These tasks read `Cargo.toml` and `target/` in the archived core checkout. They apply
only to releases through 0.4.0.

- `task committed`: refuses a checkout of core, systems, ui or this repository with
  uncommitted changes.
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
  fails on an archive that names a user or a group of the machine that packed it. It copies
  this repository's `README.md` into the archive.
- `task smoke`: `tools/smoke` on the Linux archive, unpacked into `dist/smoke.*`, never `/tmp`,
  and removed.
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
- `task stage`: uploads TARGET's archive to the draft release `staging` (never public) and
  dispatches the `macos` workflow on it, as the bot.
- `task publish`: tags this repository's commit `v<version>+core.<sha>.systems.<sha>`, pushes
  the tag and publishes the Linux and macOS archives, each with its `.sha256`, as the GitHub
  release of that tag with `notes/<version>.md` as its text, as the bot. It refuses a macOS
  archive of other commits, and a version without its committed announcement.

Their archive:

```
bin/        entaxis-systems, entaxis-realize
systems/    specs/ (the zones pillars, std, domains, vendors, brands, examples), docs/gaps.yaml (its gap log, nothing else of docs/) of the systems commit
ui/         page/ (the live page), ui-kit/ (the web assets of ui-kit) of the ui commit
entaxis/    embedded/ of this repository's commit
release.json  version, target, tag and the commits of core, systems, ui and this repository
```

The Rust core embeds nothing and finds each beside `bin/`: the library in `systems/`
(`loadsnap::stdlib_dir`), the page and the schemas in `ui/` and `entaxis/`
(`provided::release_root`).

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
  launchers read `bin/entaxis-systems` and `systems/specs` from that release directory
  and refuse a release of other commits.
- A GitHub release of its own, tag `dev-tools-v<version>+core.<sha>.systems.<sha>` on this
  repository's commit, title `entaxis-dev-tools <version> (for entaxis <entaxis version>)`,
  never marked latest (the latest release stays the language's). `task publish-dev-tools`
  refuses it unless the entaxis release it names is tagged here and its announcement is
  committed. The entaxis release's tag is found in either form, the Rust core's
  `v<version>+core.<sha>.systems.<sha>` or the Zig port's
  `v<version>+zigcore.<sha>.zigrealize.<sha>.systems.<sha>` (0.5.0 on); the developer tools'
  own tag keeps `core.<sha>`, the zigcore commit from 0.5.0 on.

## An Entaxis UI release

The UI repository owns the library, Studio, the command and its checks. This repository
publishes four binary add-ons for the same Linux and macOS targets as the runtime.
Keep the UI tag separate from the language version. Use
`ui-v<ui-version>+entaxis.<runtime-version>` and leave the runtime as the latest release.
Commit `notes/ui-<ui-version>.md` with the exact archive digests. The UI archive is extracted
at the root of its matching runtime. Its metadata lives in `entaxis-ui/release.json`.

The `Entaxis UI` workflow takes the draft tag as input and runs again on publication.
Only the download job needs access to drafts. Each native job verifies its add-on, the
matching runtime digest and the installed command with a new JSX project. The macOS jobs
also verify the ad hoc signature and refuse translation. Publish after all four jobs pass.
The language workflows select only runtime tags on release events.

## Stable Rust CLI

The Linux x86-64 Spec CLI has its own `spec-v` stable release line. Publish
only after integration. The public binary supports check, model and sim
with standard declarations, installs packages, and reads and builds with
plugins. Keep the compiler, Host and sources private.
Keep the final systems/1 release intact. The [archive guide](archive/spec/README.md) and its
[example](archive/spec/seats.spec) travel together. The public inputs contain
no compiler source. The tool lives in [tools/spec-release](tools/spec-release).

The tool releases each program of the table in `tools/spec-release/src/programs.rs`: `spec`, and
`spec-ui`, the pages of Entaxis Spec, whose source is the public repository `entaxis/entaxis-ui`.
A row holds the version, the package, the public commands, the guide with its example, and the
digests of the notices. What a release has to pass is the same for each row. Give the program as
`PROGRAM`; without it the tasks take `spec`.

Build on the distribution worker from two clean checkouts: the gated revision of
the program and this repository. The worker needs the Rust toolchain with the
x86-64 Linux musl target and the component `rust-src`, and cargo-about 0.9.1.
Give absolute paths, and a new directory in `dist/` as the output.

```sh
task -t tools/spec-release/Taskfile.yml check
task -t tools/spec-release/Taskfile.yml build PROGRAM="$PROGRAM" SOURCE="$SOURCE" OUTPUT="$OUTPUT"
task -t tools/spec-release/Taskfile.yml verify PROGRAM="$PROGRAM" DIRECTORY="$DIRECTORY"
task -t tools/spec-release/Taskfile.yml publish PROGRAM="$PROGRAM" OUTPUT="$OUTPUT" ENTRY="$ENTRY"
```

- `build` compiles twice from an empty directory without the compile cache and
  stops when the two binaries differ. It computes the path flags from the
  locked dependencies, adds the notices, then packs and verifies the archive.
- `spec-ui` carries files of its repository, whose comments name documents and records.
  The search for private text leaves out a file that GitHub gives without a credential at
  the commit of the release, compared by git's blob id, and prints its name. So push that
  commit first. Everything else in the binary is searched.
- The example of `spec-ui` is built with the released `spec`: unpack that archive into
  `OUTPUT`, or beside `DIRECTORY`, first. The row of `spec` names the version it takes. When the
  unit `ui` changes, the digest in `archive/spec-ui/shelf/.spec` changes with it.
- `notices PROGRAM="$PROGRAM" SOURCE="$SOURCE"` rewrites
  `tools/spec-release/notices/<program>.sha256`. Run it after a change of the program's lock
  file or of the toolchain, review the difference and commit it. `build` stops on a notice
  that was not reviewed.
- The release notes in `notes/` keep two open places until the final build:
  `OPEN-RELEASE-COMMIT` and `OPEN-ARCHIVE-DIGEST`. Fill them with the program's
  commit in `release.json` and the digest of the `.sha256` file and commit. `publish` stops
  while a place is open and when either is not that of the archive.
- `publish` runs on the workstation, where the bot's token is, and never on the
  worker. Never send the token to the worker. The worker builds the tool: bring
  back the output directory and `tools/spec-release/target/release/spec-release`
  to the same paths. The task runs that file and compiles nothing.
- `publish` needs the entry of the publication, a JSON file with `format` (`release-entry/1`), `program`,
  `version`, `state` (`planned`) and `open`, the list of the questions that still hold the version. An
  entry without `program` is one for `spec`. It stops without the file, on another program, version or
  state, and while a question is open, also when it only prints. The one who keeps those questions writes
  the file from the records on the day of the release.
- `publish` prints its commands and carries out none. With `-- --publish` it tags,
  pushes and creates the release as the bot.

Verify the extracted archive and its outer digest, then scan it and all public
history for disclosure. Keep required third-party notices intact. Verify the tag
and commit, both downloaded assets and the clean extracted directory again
before and after publication. Tag the distribution commit as the bot and name
the tested compiler and distribution revisions in `release.json`. The two
release assets are the archive and its `.sha256` file.

## Rules

- No credential, no personal name, no source of the language in this repository: it is public.
- Every interaction with GitHub is the bot's, never a person's account (the owner, 2026-12-06:
  "ANY interaction must be with the bot token"): a commit, a tag, a push, a release, an asset,
  a workflow run, a pull request and its merge each show who made them. `gh` runs with the bot's
  token in `GH_TOKEN` and a `GH_CONFIG_DIR` that holds no account; a push goes to
  `https://github.com/entaxis/entaxis.git` with the bot's askpass and no credential helper, never
  over ssh with a person's key. `task publish-dev-tools` does both.
- A branch lands on `main` by a fast-forward the bot pushes. The merge button of a pull request
  writes the name of the account that pressed it into the merge commit.
- An archive names no user or group of the machine that packed it (`tools/release/release`
  checks; `task build` on the path of 0.4.0 and earlier).
- A release is built from commits only (`tools/release/release` refuses a tree with uncommitted
  changes; `task committed` on the path of 0.4.0 and earlier); `dist/` is not committed.
