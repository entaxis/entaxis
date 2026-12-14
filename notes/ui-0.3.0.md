Entaxis UI 0.3.0 adds a JSX page builder and UI Studio to [Entaxis 0.7.0](https://github.com/entaxis/entaxis/releases/tag/v0.7.0%2Bzigcore.0b0651e7.zigrealize.afc57a4c.systems.06aeef67). Build a page, explore a model and compare the same component at different screen sizes. The command runs on Linux and macOS.

[Get started](https://entaxis.github.io/entaxis-ui/guide.html) · [Component gallery](https://entaxis.github.io/entaxis-ui/components.html) · [Playground](https://entaxis.github.io/entaxis-ui/playground.html) · [UI source](https://github.com/entaxis/entaxis-ui/tree/v0.3.0)

## What changed

- [UI Studio](https://github.com/entaxis/entaxis-ui/blob/v0.3.0/records/scenarios.md) pairs screenshots and measurements for each selected page or component. Preview a proposal, accept a stylesheet change or restore the original.
- [Keyboard checks](https://github.com/entaxis/entaxis-ui/blob/v0.3.0/records/exploration.md) can be derived from a local HTML publication. The reviewer tries up to 64 gestures per page and viewport. It reports unsupported controls separately. These source-level browser checks require Node.js and Playwright.
- [Graph layout](https://github.com/entaxis/entaxis-ui/blob/v0.3.0/records/graph-layout.md) fits labelled diagrams to the space available. Compare the chosen layout with a 348-candidate search in Entaxis.
- [Books](https://github.com/entaxis/entaxis-ui/blob/v0.3.0/records/interactions.md#one-screen-on-web-and-headless) uses one screen on Web and Headless. The example checks 20 reachable states and replays 88 gesture paths at each of four browser widths.

## Install

Download the UI archive for your Entaxis target and its matching `.sha256` file. Put both files in the extracted Entaxis 0.7.0 directory. Open a terminal there.

| System | Target |
| --- | --- |
| Linux on Intel or AMD | `x86_64-unknown-linux-gnu` |
| Linux on Arm64 | `aarch64-unknown-linux-gnu` |
| macOS on Apple silicon | `aarch64-apple-darwin` |
| macOS on Intel | `x86_64-apple-darwin` |

Replace the target in the first line with yours. On Linux you can also use `sha256sum -c` for the checksum.

```sh
target=x86_64-unknown-linux-gnu
archive="entaxis-ui-0.3.0-$target.tar.gz"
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

## Distribution

The add-on installs the command in `bin` and its metadata and notices in `entaxis-ui`. The Linux x86-64 build includes a compiled planner. The other targets run the same planner using the installed Entaxis engine. The command embeds readable UI definitions and browser assets. The source checkout and example projects are available separately. The macOS executables are signed ad hoc and are not notarized. This release covers the command and Studio. The SwiftUI application has a separate verification process.

## SHA-256

```text
d2ab3e9a5b7d9976886e9e5ed07cc649f18341b38ba0fec8c8bd12686335e439  entaxis-ui-0.3.0-aarch64-apple-darwin.tar.gz
7a4be7f763d91a6d2ed333cdc71d8582a3362e5db4cbe5c64de4561263850bca  entaxis-ui-0.3.0-aarch64-unknown-linux-gnu.tar.gz
6d816719d4b09c59a39900dc0fa3d04733159e25d2c693bbc375877b48c7d16d  entaxis-ui-0.3.0-x86_64-apple-darwin.tar.gz
98c84f9b19c647d8a26899b3bf61852bc3c5542d1896bc4ddfa8d68ad0c4ab23  entaxis-ui-0.3.0-x86_64-unknown-linux-gnu.tar.gz
```
