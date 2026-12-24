Entaxis UI 0.5.1 keeps offline Studio reviews out of published websites. It uses [Entaxis 0.7.3](https://github.com/entaxis/entaxis/releases/tag/v0.7.3%2Bzigcore.deb06b0c.zigrealize.31137c16.systems.52ace167) on Linux and macOS.

[Try Studio](https://entaxis.github.io/entaxis-ui/try.html) · [Get started](https://entaxis.github.io/entaxis-ui/guide.html) · [Component gallery](https://entaxis.github.io/entaxis-ui/components.html) · [Playground](https://entaxis.github.io/entaxis-ui/playground.html) · [UI source](https://github.com/entaxis/entaxis-ui/tree/v0.5.1)

## What changed

- `entaxis-ui test --ui` now rejects output inside the application's `assets/` directory, including paths through a symbolic link. It checks the destination before creating a directory.
- `entaxis-ui build` refuses a Studio review in the assets, even when its project file has been renamed. A refused build leaves the last published site in place.
- The documentation workflow checks the asset inventory and tests the exact directory prepared for GitHub Pages.

## Upgrading

Keep offline reviews in the default private cache. If a build reports a private Studio review in assets, move the review to a private directory outside the site and rebuild. Review the files you have already deployed separately. Upgrading the CLI cannot change a previously deployed site.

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
archive="entaxis-ui-0.5.1-$target.tar.gz"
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

For [local verification](https://github.com/entaxis/entaxis-ui/blob/v0.5.1/records/exploration.md) install Node.js 22, then run these commands once before starting Studio.

```sh
tools="$ENTAXIS_HOME/entaxis-ui/browser"
npm install --prefix "$tools" --no-save --ignore-scripts playwright@1.65.0
"$tools/node_modules/.bin/playwright" install chromium-headless-shell
```

The published pages have no Node.js dependency. Install the matching Entaxis 0.7.3 runtime in a fresh directory and keep the add-on files together.

## Distribution

The add-on installs the command and optional browser driver in `bin`. The driver files, metadata and notices live in `entaxis-ui`. The Linux x86-64 build includes a compiled planner. The other targets run the same planner using the installed Entaxis engine. The command embeds readable UI definitions and browser assets. The source checkout and example projects are available separately. The macOS executables use ad hoc signatures without notarization. This release covers the command and Studio. The SwiftUI application has a separate verification process.

## SHA-256

```text
078572ae61fd0819ea219675eed6cd47fa2e604b1438135901d6817a168f3ec1  entaxis-ui-0.5.1-aarch64-apple-darwin.tar.gz
d66b0017e452044040f18be1469f6648175880dc3aae84584b810b0aa1bf995b  entaxis-ui-0.5.1-aarch64-unknown-linux-gnu.tar.gz
fd7e56b98ca17fa533ba4d6f095a3416b59863a49fa7c945dd21a7769e4945a7  entaxis-ui-0.5.1-x86_64-apple-darwin.tar.gz
d3d2b7b965d83469c6538b7282c7e902b133e5f0916dcf7dbbc59182201da46e  entaxis-ui-0.5.1-x86_64-unknown-linux-gnu.tar.gz
```

## Third-party code

This release holds translations of mathematical functions from the GNU C Library 2.44 (GNU LGPL 2.1 or
later), from FreeBSD's msun and from musl, and tables made from Unicode data. The file
`THIRD-PARTY-NOTICES` in the archive does not name them. Their notices, the licence texts and the
source of the translation from the GNU C Library are in
[`third-party/`](https://github.com/entaxis/entaxis/blob/main/third-party/README.md).
