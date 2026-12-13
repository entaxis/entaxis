Entaxis developer tools 0.4.3 run on entaxis 0.6.3. The archive
includes the language server, scenario debugger, MCP server, editor
plugin, VS Code extension and Helix configuration.

## Changes since 0.4.2

- The language server and MCP server use the 0.6.3 grammar, diagnostic
  locations and catalog. The language server indexes identifiers for
  code lenses and completions with fewer interpreter evaluations.
- The MCP server excludes `.git`, `.env`, `.env.*`, `.entaxis-run` and
  `node_modules` by default. Set `ENTAXIS_DEV_MCP_DENY` to replace the
  list with colon-separated patterns. A value of `none` disables the list.
- The plugin includes guidance on building an application screen
  from a specification.
- The upgrade tool selects the matching release on Intel Macs, Apple
  silicon and Linux x86-64.

## Install

Download the entaxis 0.6.3 archive and its checksum for your platform.
Verify both archives before extracting them. For Linux x86-64 run

```sh
sha256sum -c entaxis-0.6.3-x86_64-unknown-linux-gnu.tar.gz.sha256
sha256sum -c entaxis-dev-tools-0.4.3.tar.gz.sha256
tar xzf entaxis-0.6.3-x86_64-unknown-linux-gnu.tar.gz
tar xzf entaxis-dev-tools-0.4.3.tar.gz -C entaxis-0.6.3-x86_64-unknown-linux-gnu
```

On macOS use `shasum -a 256 -c` and the matching Darwin archive.
The tools require Core `159d0599` and catalog `45b29609`.
See `entaxis-dev-tools/README.md` for editor setup. The VS Code
extension is `entaxis-dev-tools/vscode/entaxis-vscode-0.4.3.vsix`.

## SHA-256

```text
6ce6da3614d34ae16e64bc3467f1737ab6edf1f633dc15aae1072a729fe2ad50  entaxis-dev-tools-0.4.3.tar.gz
```
