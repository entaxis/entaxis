# entaxis

A release of entaxis:systems/1: `entaxis-systems`, the language's command line, and
`entaxis-realize`, its realization tool, with the standard library, the catalog of packages and
the language reference. `release.json` names the version and the commits the archive is built
from. Keep the directories together: the binaries find `systems/` and `ui/` beside `bin/`.

## Archives

Each release has one archive per target, each with its `.sha256`, on
https://github.com/entaxis/entaxis/releases:

| target | for |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux on x86-64, any distribution (static binaries) |
| `aarch64-unknown-linux-gnu` | Linux on 64-bit ARM (AArch64, ARMv8.0-A or later), any distribution (static binaries) |
| `aarch64-apple-darwin` | macOS 13 or later on Apple silicon (M1 or later) |
| `x86_64-apple-darwin` | macOS 13 or later on an Intel processor |

The archive of a target is `entaxis-<version>-<target>.tar.gz`.

## Install

1. Download the archive and its `.sha256`, check the sum and unpack. No account is needed:

   ```sh
   curl -fLO https://github.com/entaxis/entaxis/releases/latest/download/entaxis-<version>-<target>.tar.gz
   curl -fLO https://github.com/entaxis/entaxis/releases/latest/download/entaxis-<version>-<target>.tar.gz.sha256
   sha256sum -c entaxis-<version>-<target>.tar.gz.sha256      # on macOS: shasum -a 256 -c
   tar xzf entaxis-<version>-<target>.tar.gz
   ```

   With the GitHub command line, `gh release download -R entaxis/entaxis -p
   'entaxis-*-<target>.tar.gz*'` fetches both files of the latest release. Another release's
   files are on its page.

   On macOS: the binaries are signed ad hoc and not notarized. macOS quarantines an archive
   downloaded in a browser and refuses to start its binaries. Clear that once:
   `xattr -dr com.apple.quarantine entaxis-<version>-<target>`.

2. Move the whole directory to its place and put its `bin/` on `PATH`. Do not copy the binaries
   out of it: they find the library beside `bin/`.

   ```sh
   mkdir -p "$HOME/.local/share/entaxis-releases"
   mv entaxis-<version>-<target> "$HOME/.local/share/entaxis-releases/"
   ln -sfn entaxis-<version>-<target> "$HOME/.local/share/entaxis-releases/current"
   export PATH="$HOME/.local/share/entaxis-releases/current/bin:$PATH"
   ```

   Add the `export` line to your shell's startup file (`.bashrc`, `.zshrc`) to keep it. A later
   release goes beside this one; `ln -sfn` moves `current` to it, or back. The developer tools'
   `tools/upgrade` installs releases into the same directory and moves the same link.

3. Check it:

   ```sh
   entaxis-systems --version
   ```

   It prints the version and the commits the binary is built from, as `release.json` names them.

## Get started

A package is a `.spec` file; a directory of them is a world. Run `entaxis-systems check` in the
world's directory. Start reading at `docs/reference/01-tour.md`; `docs/reference/10-commands.md`
describes every command.

## Developer tools

The language server, the scenario debugger, the MCP server for agents, the Claude Code plugin,
the VS Code extension and the Helix configuration are not in this archive. They are released
apart: `entaxis-dev-tools-<version>.tar.gz` with its `.sha256`, one archive for Linux and macOS,
in the releases titled `entaxis-dev-tools <version> (for entaxis <entaxis version>)`.

The two are pinned to each other. A release of the developer tools is built for one entaxis
release, which its title names; its `entaxis-dev-tools/release.json` names that release's
version and its `core` and `systems` commits, and its launchers refuse to start beside any other
entaxis release. Take the one whose title names this release, and unpack it into this
directory, beside `bin/` and `systems/`:

```sh
cd "$HOME/.local/share/entaxis-releases/current"
gh release download -R entaxis/entaxis '<its tag>' -p 'entaxis-dev-tools-*'
sha256sum -c entaxis-dev-tools-<version>.tar.gz.sha256      # on macOS: shasum -a 256 -c
tar xzf entaxis-dev-tools-<version>.tar.gz
```

Both files are on the release's page too. Then read `entaxis-dev-tools/README.md`. When no release of the developer tools names this
entaxis release, they do not run on it: their `tools/upgrade` installs the newest developer tools
together with the entaxis release they are built for.

## What the archive holds

```
bin/entaxis-systems    the command line: check, test, simulate, model-check, serve and more
bin/entaxis-realize    the realization tool: serve, validate, write programs, client and more
systems/               the standard library and the catalog: specs/ (its zones), docs/gaps.yaml (its gap log), entaxis.library.yaml
ui/                    page/ (the live page of entaxis-systems serve) and ui-kit/ (its web assets)
entaxis/embedded/      the published schemas entaxis-realize validate checks against (the binaries embed them too)
docs/reference/        the reference of the language and of its commands, in Markdown
docs/format.md         the complete text printed by entaxis-systems format show
docs/gaps.yaml         the runtime gap log, with individual entries under docs/gaps/
lib/entaxis_systems.wasm  the interpreter used by generated browser pages
LICENSE                the licence of the binaries' own code, Apache-2.0
THIRD-PARTY-NOTICES    the third-party parts of the binaries, each with its licence text
release.json           the version, the target, the tag and the commits the archive is built from
```

`ENTAXIS_STDLIB` and `ENTAXIS_UI_DIR` name another library and another page directory than the
ones beside `bin/`.

## Platforms

- Linux: the binaries are static and run on any distribution, on x86-64 or on 64-bit ARM
  (AArch64, ARMv8.0-A or later, with 4, 16 or 64 KiB pages). Model checking runs on the CPU; the
  optional external Vulkan provider is not in the archive. On 64-bit ARM, `realize --run` and
  `--conform` with `--mode machine-sys` or `machine-rt` are refused, since those modes run x86-64
  Linux programs (the message names the AArch64 Linux program `--out` writes); `--mode eval` and
  `--mode wasm` run as on x86-64.
- macOS, on Apple silicon and on Intel processors alike: the binaries link the system's own
  library, libSystem, alone. What macOS cannot do as Linux does is refused with a message that
  names the system: a pinned program does not start (macOS cannot start a sealed copy of a
  program's bytes); a program under a sandbox policy is refused with `no sandbox on macos`;
  `realize --run` and `--conform` with `--mode machine-sys` or `machine-rt` are refused, since
  those modes run x86-64 Linux programs (on Apple silicon the message names the macOS program
  `--out` writes, which an Intel Mac does not run either). `--mode eval` and `--mode wasm` run as
  on Linux.

## Replay data

Treat replay files as sensitive. The search record shown masks secret parameters, but
`check-model --write-scenario` keeps the values given in the replay file, so that the scenario
can run again.
