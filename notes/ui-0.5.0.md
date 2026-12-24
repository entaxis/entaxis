Entaxis UI 0.5.0 lets you run stateful interactions from Studio and compare the results across revisions. It uses [Entaxis 0.7.3](https://github.com/entaxis/entaxis/releases/tag/v0.7.3%2Bzigcore.deb06b0c.zigrealize.31137c16.systems.52ace167) on Linux and macOS.

[Try Studio](https://entaxis.github.io/entaxis-ui/try.html) · [Get started](https://entaxis.github.io/entaxis-ui/guide.html) · [Component gallery](https://entaxis.github.io/entaxis-ui/components.html) · [Playground](https://entaxis.github.io/entaxis-ui/playground.html) · [UI source](https://github.com/entaxis/entaxis-ui/tree/v0.5.0)

## What changed

- **Run interactions** discovers finite screens from the application's declarations. Books exercises 72 keyboard paths at each of four sizes. Open a result to inspect its JSX.
- **Replay** starts a fresh browser. In the Shelf example a temporary service refuses a changed session and a duplicate title. Studio corrects the draft, reads back the accepted write and verifies it again after restarting the service.
- **Action evidence** separates discovered sites, model coverage, browser checks and independent owner reads. Connected previews grant no write access. Incomplete cases stay visible.
- **Verify change** checks the original and proposed controls, including labels, destinations and keyboard paths. Changes without a matching check block acceptance. Rejected pages can keep their original layout while the rest of the proposal runs again. The 320 px viewport stays outside the search.
- **Local IDE jobs** support inspect, run, status and replay. Publication jobs include clean build time. Studio owns acceptance and undo.
- The Entaxis command planner now interprets project manifests. Fix conflicting key spellings such as `flow` and `Flow` before upgrading.

[Run the examples](https://github.com/entaxis/entaxis-ui/blob/v0.5.0/records/interactions.md#run-and-replay-stateful-interactions-in-studio) from the matching source checkout. The finite examples describe bounded checks. Application writes require an isolated owner and an independent read.

## Install

Download the UI archive for your Entaxis target and its matching `.sha256` file. Put both files in the extracted Entaxis 0.7.3 directory. Open a terminal there.

| System | Target |
| --- | --- |
| Linux on Intel or AMD | `x86_64-unknown-linux-gnu` |
| Linux on Arm64 | `aarch64-unknown-linux-gnu` |
| macOS on Apple silicon | `aarch64-apple-darwin` |
| macOS on Intel | `x86_64-apple-darwin` |

Replace the target in the first line with yours. On Linux you can also use `sha256sum -c` for the checksum.

```sh
target=x86_64-unknown-linux-gnu
archive="entaxis-ui-0.5.0-$target.tar.gz"
shasum -a 256 -c "$archive.sha256"
tar -xzf "$archive"
export ENTAXIS_HOME="$PWD"
export PATH="$ENTAXIS_HOME/bin:$PATH"
cd ..
entaxis-ui init hello
entaxis-ui build hello
entaxis-ui test hello
entaxis-ui dev hello --ui
```

Open `build/site/index.html` for the static page. The last command opens Studio on loopback. Use trusted local projects. The development server reads project sources.

## Optional browser checks

For [local verification](https://github.com/entaxis/entaxis-ui/blob/v0.5.0/records/exploration.md) install Node.js 22, then run these commands once before starting Studio.

```sh
tools="$ENTAXIS_HOME/entaxis-ui/browser"
npm install --prefix "$tools" --no-save --ignore-scripts playwright@1.65.0
"$tools/node_modules/.bin/playwright" install chromium-headless-shell
```

The published pages have no Node.js dependency. When upgrading from UI 0.4.0, install the matching Entaxis 0.7.3 runtime in a fresh directory and keep the add-on files together.

## Distribution

The add-on installs the command and optional browser driver in `bin`. The driver files, metadata and notices live in `entaxis-ui`. The Linux x86-64 build includes a compiled planner. The other targets run the same planner using the installed Entaxis engine. The command embeds readable UI definitions and browser assets. The source checkout and example projects are available separately. The macOS executables use ad hoc signatures without notarization. This release covers the command and Studio. The SwiftUI application has a separate verification process.

## SHA-256

```text
360c119b6163b057375dfcb00e4c523c29f2320bac09a2354c40a894a5694a42  entaxis-ui-0.5.0-aarch64-apple-darwin.tar.gz
8af22a5e9732fe841dbbc152fa41feeeaddd9bc64c6b1cbd9a987d37d184bdbf  entaxis-ui-0.5.0-aarch64-unknown-linux-gnu.tar.gz
c6885f2df320443d4d51cc8c57a64d1af3e4afd4b4884f477bcf8a4bd65715fa  entaxis-ui-0.5.0-x86_64-apple-darwin.tar.gz
6166bc87311d3ef939b1d5c3e907d207bb35f524bc0a7f20bfd9a08669adf208  entaxis-ui-0.5.0-x86_64-unknown-linux-gnu.tar.gz
```

## Third-party code

This release holds translations of mathematical functions from the GNU C Library 2.44 (GNU LGPL 2.1 or
later), from FreeBSD's msun and from musl, and tables made from Unicode data. The file
`THIRD-PARTY-NOTICES` in the archive does not name them. Their notices, the licence texts and the
source of the translation from the GNU C Library are in
[`third-party/`](https://github.com/entaxis/entaxis/blob/main/third-party/README.md).
