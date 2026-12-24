Entaxis UI 0.4.0 brings keyboard checks and before-and-after browser evidence to Studio on [Entaxis 0.7.2](https://github.com/entaxis/entaxis/releases/tag/v0.7.2%2Bzigcore.87d59f20.zigrealize.188aba3a.systems.5375fcfb). Run the documentation project in your browser or verify a change against a local build. The command runs on Linux and macOS.

[Try Studio](https://entaxis.github.io/entaxis-ui/try.html) · [Get started](https://entaxis.github.io/entaxis-ui/guide.html) · [Component gallery](https://entaxis.github.io/entaxis-ui/components.html) · [Playground](https://entaxis.github.io/entaxis-ui/playground.html) · [UI source](https://github.com/entaxis/entaxis-ui/tree/v0.4.0)

## What changed

- **Try it** opens the documentation project inside Studio. Explore the page tree, inspect controls, see the measured results and try spacing changes in the tab.
- **Run keyboard checks** exercises a publication in Chromium. The documentation run checked 186 interactions across four viewport widths with zero failures and zero unsupported interactions. Other sites report untested behavior separately.
- **Source** opens the declaring JSX. **Container** identifies a renderer-generated control’s nearest declared ancestor.
- **Verify change** rebuilds the baseline and proposal in separate directories. Inspect layout measurements, timing samples and keyboard results, including the 320 px viewport held out of the spacing search. Studio refuses a regression. The user decides whether to apply a verified change.

## Install

Download the UI archive for your Entaxis target and its matching `.sha256` file. Put both files in the extracted Entaxis 0.7.2 directory. Open a terminal there.

| System | Target |
| --- | --- |
| Linux on Intel or AMD | `x86_64-unknown-linux-gnu` |
| Linux on Arm64 | `aarch64-unknown-linux-gnu` |
| macOS on Apple silicon | `aarch64-apple-darwin` |
| macOS on Intel | `x86_64-apple-darwin` |

Replace the target in the first line with yours. On Linux you can also use `sha256sum -c` for the checksum.

```sh
target=x86_64-unknown-linux-gnu
archive="entaxis-ui-0.4.0-$target.tar.gz"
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

For [local verification](https://github.com/entaxis/entaxis-ui/blob/v0.4.0/records/exploration.md) install Node.js 22, then run these commands once before starting Studio.

```sh
tools="$ENTAXIS_HOME/entaxis-ui/browser"
npm install --prefix "$tools" --no-save --ignore-scripts playwright@1.65.0
"$tools/node_modules/.bin/playwright" install chromium-headless-shell
```

The published pages have no Node.js dependency. When upgrading from UI 0.3.0, install the matching Entaxis 0.7.2 runtime in a fresh directory and keep the add-on files together.

## Distribution

The add-on installs the command and optional browser driver in `bin`. The driver files, metadata and notices live in `entaxis-ui`. The Linux x86-64 build includes a compiled planner. The other targets run the same planner using the installed Entaxis engine. The command embeds readable UI definitions and browser assets. The source checkout and example projects are available separately. The macOS executables are signed ad hoc and are not notarized. This release covers the command and Studio. The SwiftUI application has a separate verification process.

## SHA-256

```text
df806b6cf2bc13f01406c82620cc2491c10dce75681fc3ffe2297ad7a0c5c040  entaxis-ui-0.4.0-aarch64-apple-darwin.tar.gz
2bb000b2d3f0934c3fe99c19000dd5545e6a91677c34c4ffa771db3156975c8e  entaxis-ui-0.4.0-aarch64-unknown-linux-gnu.tar.gz
0dd2f9ece2c0a892b4a3ddc8bde0c12ab5419e4793c6f7c681108166ffae5963  entaxis-ui-0.4.0-x86_64-apple-darwin.tar.gz
45965df8ffe98c5354be0dee9e7be327fa8d8a883d73371c19660a85794fdfcd  entaxis-ui-0.4.0-x86_64-unknown-linux-gnu.tar.gz
```

## Third-party code

This release holds translations of mathematical functions from the GNU C Library 2.44 (GNU LGPL 2.1 or
later), from FreeBSD's msun and from musl, and tables made from Unicode data. The file
`THIRD-PARTY-NOTICES` in the archive does not name them. Their notices, the licence texts and the
source of the translation from the GNU C Library are in
[`third-party/`](https://github.com/entaxis/entaxis/blob/main/third-party/README.md).
