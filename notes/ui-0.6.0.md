Entaxis UI 0.6.0 adds reproducible keyboard walks to Studio. The add-on includes Books, a small editor you can run without a source checkout. It runs with [Entaxis 0.7.3](https://github.com/entaxis/entaxis/releases/tag/v0.7.3%2Bzigcore.deb06b0c.zigrealize.31137c16.systems.52ace167) on Linux and macOS.

[Try Studio](https://entaxis.github.io/entaxis-ui/try.html) · [Get started](https://entaxis.github.io/entaxis-ui/guide.html) · [Component gallery](https://entaxis.github.io/entaxis-ui/components.html) · [UI source](https://github.com/entaxis/entaxis-ui/tree/v0.6.0)

## What changed

- **Browser walks** follow enabled actions on a finite screen. Books runs 16 sequences of 12 keystroke interactions at each of four widths. The 768 visits can return to the same state and uncover a problem that only happens after a dialog closes.
- **Keyboard selection** uses an option’s visible initial when it identifies a single enabled choice. Studio checks focus when reversing a choice and verifies the selected value after each step.
- **Replay** uses the same seed and source revision in a fresh browser. Inspect the first blocked step and follow **Source** to the component. Repeated checked JSX includes preserve the component that defined each node.
- **Measurements** distinguish keyboard paths, walk steps, blocked walks and maximum reach. A missing measurement blocks approval. The optional IDE integration receives summary measurements. Detailed traces stay in Studio.
- **Publication checks** refuse a Studio review inside project assets and protect previously published output. Keep reviews private. They contain project data.
- **Command planning** for stylesheets and Studio bundles now lives in Entaxis. The command still includes a native host.

## Install

Extract the matching Entaxis 0.7.3 archive into a fresh directory. Place the UI archive and its checksum file in the extracted runtime root, alongside `bin`. Choose the same target for both downloads.

| System | Target |
| --- | --- |
| Linux on Intel or AMD | `x86_64-unknown-linux-gnu` |
| Linux on Arm64 | `aarch64-unknown-linux-gnu` |
| macOS on Apple silicon | `aarch64-apple-darwin` |
| macOS on Intel | `x86_64-apple-darwin` |

Run these commands from the runtime root. Replace the first line with your target. Linux also supports `sha256sum -c`.

```sh
target=x86_64-unknown-linux-gnu
archive="entaxis-ui-0.6.0-$target.tar.gz"
shasum -a 256 -c "$archive.sha256"
tar -xzf "$archive"
export ENTAXIS_HOME="$PWD"
export PATH="$ENTAXIS_HOME/bin:$PATH"
```

Page builds and Studio startup work without Node.js. The browser checks below use Node.js 22, Playwright and Chromium.

## Walk through Books

Start in a writable directory with no existing `books` folder. Install the optional browser tools once, then open a copy of the example.

```sh
tools="$ENTAXIS_HOME/entaxis-ui/browser"
npm install --prefix "$tools" --no-save --ignore-scripts playwright@1.65.0
"$tools/node_modules/.bin/playwright" install chromium-headless-shell
cp -R "$ENTAXIS_HOME/entaxis-ui/examples/books" ./books
entaxis-ui dev books --ui
```

Choose **Run interactions**, expand a viewport under **Browser walks** and open the first walk. Look for focus returning to the Edit button after the dialog closes. Choose **Replay** to repeat the run. [Try the focus regression](https://github.com/entaxis/entaxis-ui/blob/v0.6.0/records/interactions.md#run-and-replay-stateful-interactions-in-studio) in the writable copy.

The hosted Studio replays the documentation site. Books uses a finite local model. Service checks use a separate disposable fixture. Use the development server only with trusted projects.

## Distribution

The [installed checks](https://github.com/entaxis/entaxis/actions/runs/49630833481) passed on Intel macOS and both Linux targets. GitHub could not assign an Apple silicon runner. The Apple silicon archive is included with its checksum. Native signature verification and the installed Studio checks on Apple silicon remain unverified for this release.

The add-on provides the command and optional browser driver in `bin`. The library, example, notices and browser resources are readable. The Linux x86-64 add-on includes a compiled planner. The other targets run the same planner using the installed Entaxis engine. The macOS executables use ad hoc signatures without notarization. This release covers the command and Studio. The SwiftUI application has a separate verification process.

## SHA-256

```text
0f6130496c355c97d0e887b64a0751925d0d39808ed7a8312cd4689e57dd633f  entaxis-ui-0.6.0-aarch64-apple-darwin.tar.gz
89279ac93c293966d001d1ecebb6159c0ae1aaeee4ea5dc2d91c983c2f371307  entaxis-ui-0.6.0-aarch64-unknown-linux-gnu.tar.gz
c898ffc2b616b8ac0af783ef3156be1f5652697cbeec5f700fc8aaa61d44a299  entaxis-ui-0.6.0-x86_64-apple-darwin.tar.gz
f2920368b42ae65577cd86e9213e39618d9cfaf2139f2f1f4eebc86a509a60d6  entaxis-ui-0.6.0-x86_64-unknown-linux-gnu.tar.gz
```

## Third-party code

This release holds translations of mathematical functions from the GNU C Library 2.44 (GNU LGPL 2.1 or
later), from FreeBSD's msun and from musl, and tables made from Unicode data. The file
`THIRD-PARTY-NOTICES` in the archive does not name them. Their notices, the licence texts and the
source of the translation from the GNU C Library are in
[`third-party/`](https://github.com/entaxis/entaxis/blob/main/third-party/README.md).
