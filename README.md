# entaxis

## Entaxis 2 (preview 2.0.0-rc.9)

[Entaxis v2 Preview (2.0.0-rc.9)](https://github.com/entaxis/entaxis/releases/tag/entaxis-v2.0.0-rc.9)
is a pre-release, published on 2027-01-01. Its `entaxis` program checks, tests and generates code
from `systems 2` specifications. Each archive holds `entaxis` and `entaxis-dev-tools`, for LSP
and MCP; the Linux archives also hold the static worker `entaxis-live`. The release page has the
notes, with what changes for someone who comes from 2.0.0-rc.8.

There is one archive per target, `entaxis-2.0.0-rc.9-<target>.tar.gz`, each with its `.sha256`:

| target | for |
|---|---|
| `aarch64-apple-darwin` | macOS on Apple Silicon |
| `x86_64-apple-darwin` | macOS on an Intel processor |
| `x86_64-unknown-linux-musl` | Linux on x86-64 (static, musl) |
| `aarch64-unknown-linux-musl` | Linux on ARM64 (static, musl) |

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/entaxis-v2.0.0-rc.9/entaxis-2.0.0-rc.9-<target>.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/entaxis-v2.0.0-rc.9/entaxis-2.0.0-rc.9-<target>.tar.gz.sha256
sha256sum -c entaxis-2.0.0-rc.9-<target>.tar.gz.sha256      # on macOS: shasum -a 256 -c
```

The sections below are the other releases of this repository: Entaxis Spec (the `spec` program),
its UI plugin, and Entaxis 0.7.5 (`entaxis-systems` and `entaxis-realize` for entaxis:systems/1).

## Entaxis Spec 0.4.11

The full `spec` CLI for Linux x86-64 validates, tests, inspects, simulates, and builds `.spec`
models locally with no Rust toolchain required — see the [0.4.11 release notes](notes/spec-0.4.11.md).

- **`check`** — validate `.spec` models and report open obligations
- **`test`** — check a project and run its scenario and property test suites
- **`model`** — export a model's structured JSON representation
- **`sim`** — run scenarios and inspect step traces or final state
- **`build`** — compile targets (`--target cir/wasi-wasm32`, `--target rust`, `--compose`, `--helm`, `--oci`, `--member`) and run writer plugins (such as [Entaxis Spec UI](notes/spec-ui-0.1.0.md))
- **`install` / `read` / `fmt` / `routes` / `explore` / `measure`** — manage packages, readers, formatting, route tables, state-space exploration, and measures

Each archive includes a [seat-reservation example](archive/spec/seats.spec) and a
[quick start guide](archive/spec/README.md).

## Entaxis Spec UI 0.1.0

[Entaxis Spec UI](notes/spec-ui-0.1.0.md) for Linux x86-64 is a plugin for Entaxis Spec. It
reads screens written in JSX and writes web pages. The archive includes an
[example of a reading list](archive/spec-ui/shelf) and a [quick start](archive/spec-ui/README.md).
Its source is [entaxis/entaxis-ui](https://github.com/entaxis/entaxis-ui).

## Entaxis 0.7.5

Binary releases of entaxis:systems/1: `entaxis-systems`, the language's command line, and
`entaxis-realize`, its realization tool, with the standard library, the catalog of packages and
the language reference.

The source is not published. Each release is built from commits that passed their checks
together; its `release.json` names them, and `entaxis-systems --version` names the binary's.
[`archive/README.md`](archive/README.md) is the README every archive carries: what it holds,
the platforms, the developer tools.

`embedded/` holds the published schemas `entaxis-realize validate` checks against: the JSON
Schema, OpenAPI and AsyncAPI metaschemas and a Kubernetes 1.31 subset. A release carries the same
files under `entaxis/embedded/`, and its binaries embed them.

### Runtime archives

Each release has one archive per target, `entaxis-<version>-<target>.tar.gz`, each with its
`.sha256`. The newest release of this line is
[0.7.5](https://github.com/entaxis/entaxis/releases/tag/v0.7.5%2Bzigcore.95103f3b.zigrealize.5f118824.systems.799a2fea),
published on 2026-12-15. The address `releases/latest` no longer opens it: it opens a release of
Entaxis Spec.

| target | for |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux on x86-64, any distribution (static binaries) |
| `aarch64-unknown-linux-gnu` | Linux on 64-bit ARM (AArch64, ARMv8.0-A or later), any distribution (static binaries) |
| `aarch64-apple-darwin` | macOS 13 or later on Apple silicon (M1 or later) |
| `x86_64-apple-darwin` | macOS 13 or later on an Intel processor |

### Install the runtime

`<version>` is the release's version, `<target>` a target from the table and `<tag>` the release's
tag as its page shows it, for 0.7.5 `v0.7.5%2Bzigcore.95103f3b.zigrealize.5f118824.systems.799a2fea`.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/<tag>/entaxis-<version>-<target>.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/<tag>/entaxis-<version>-<target>.tar.gz.sha256
sha256sum -c entaxis-<version>-<target>.tar.gz.sha256      # on macOS: shasum -a 256 -c
tar xzf entaxis-<version>-<target>.tar.gz
mkdir -p "$HOME/.local/share/entaxis-releases"
mv entaxis-<version>-<target> "$HOME/.local/share/entaxis-releases/"
ln -sfn entaxis-<version>-<target> "$HOME/.local/share/entaxis-releases/current"
export PATH="$HOME/.local/share/entaxis-releases/current/bin:$PATH"
entaxis-systems --version
```

Keep the directory whole: the binaries find the library beside `bin/`. Add the `export` line to
your shell's startup file to keep it. On macOS the binaries are signed ad hoc and not notarized;
an archive downloaded in a browser is quarantined, and `xattr -dr com.apple.quarantine
entaxis-<version>-<target>` clears that once. [`archive/README.md`](archive/README.md#install)
explains each step.

## Entaxis UI

[Entaxis UI](https://entaxis.github.io/entaxis-ui/) builds pages from typed JSX.
UI Studio runs scenarios and compares components at different screen sizes.
Install the runtime version named by the UI release. Extract the UI add-on for the same
target into that runtime directory. The [installation guide](https://github.com/entaxis/entaxis-ui#build-a-page)
includes the download, checksum and first build.

## Developer tools

The language server, the scenario debugger, the MCP server for agents, the Claude Code plugin,
the VS Code extension and the Helix configuration are released apart, as
`entaxis-dev-tools-<version>.tar.gz` with its `.sha256`, one archive for Linux and macOS, in the
releases titled `entaxis-dev-tools <version> (for entaxis <entaxis version>)`. Each is built for
the one entaxis release its title names and refuses to run beside another. Unpack it into that
release's directory, then read its `entaxis-dev-tools/README.md`:

```sh
cd "$HOME/.local/share/entaxis-releases/current"
gh release download -R entaxis/entaxis '<its tag>' -p 'entaxis-dev-tools-*'
sha256sum -c entaxis-dev-tools-<version>.tar.gz.sha256      # on macOS: shasum -a 256 -c
tar xzf entaxis-dev-tools-<version>.tar.gz
```

Its tag is `dev-tools-v<version>+core.<commit>.systems.<commit>`, as the release's page shows.

## Third-party code

The released archives hold parts of other projects, each under its own licence. An archive names most of them
in its file `THIRD-PARTY-NOTICES`. [`third-party/`](third-party/README.md) names the ones that this
file leaves out, with their licence texts and the source of the functions that come from the GNU C
Library (GNU LGPL 2.1 or later).
