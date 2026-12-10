A patch release of the developer tools of entaxis:systems/1 for entaxis 0.5.0: it adds an upgrade
command. Unpack it into an unpacked entaxis 0.5.0 release, beside its `bin/` and `systems/`, as
0.4.0; it refuses any other entaxis release.

## Highlights

- **`tools/upgrade`.** One command installs the newest developer tools with the entaxis release
  they are built for, from this project's GitHub releases, with no account:

  ```
  entaxis-dev-tools/tools/upgrade            # install and switch
  entaxis-dev-tools/tools/upgrade --check    # exit 3 when an upgrade is there, 0 when up to date
  ```

  Each archive is held to its `.sha256` before it is unpacked. Releases go to
  `~/.local/share/entaxis-releases/entaxis-<version>-<target>/` (`--home` or
  `ENTAXIS_RELEASES_HOME` for another place), and `current` there links the newest. Point VS
  Code's `entaxis.server.command`, Helix's `languages.toml` and Claude Code's plugin marketplace
  at `~/.local/share/entaxis-releases/current/entaxis-dev-tools/` once, and every later upgrade
  reaches them at their next start. With `code` on `PATH` it also installs the new VS Code
  extension. The release before stays beside it for a way back. `--check` suits a timer.

## Changes since 0.4.0

- The archive holds `docs/gaps.yaml`, the gap log of the tools in the language's own format
  (`entaxis:systems-gaps/1`): the checks of the tools' world read it at every start.
- The plugin's `components` skill tells to type a large store (a record type or a typed map) and
  to cut its writes, and keeps `Any` only for a value of several shapes no union type names yet.

## Install

```
tar xzf entaxis-0.5.0-<target>.tar.gz
tar xzf entaxis-dev-tools-0.4.1.tar.gz -C entaxis-0.5.0-<target>
```

Or, from an unpacked 0.4.1: `entaxis-dev-tools/tools/upgrade`. Then follow
`entaxis-dev-tools/README.md` for your editor. A VS Code user installs
`vscode/entaxis-vscode-0.4.1.vsix` over the earlier extension (`tools/upgrade` does that itself
when `code` is on `PATH`).

## Known and open

As in 0.4.0. `tools/upgrade` was run on Linux only.
