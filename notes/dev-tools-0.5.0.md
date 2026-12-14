Entaxis Dev Tools 0.5.0 works with [Entaxis 0.7.1](https://github.com/entaxis/entaxis/releases/tag/v0.7.1%2Bzigcore.fe169cab.zigrealize.bd3c368a.systems.ce7eb8a0). The archive includes the language server, debugger, MCP server, editor plugin, VS Code extension and Helix configuration.

## Changes since 0.4.3

- The tools use the 0.7.1 grammar, command reference and catalog.
- Code lenses now look up token positions in two precomputed lists. The typing replay used 46,976 fewer expression evaluations with the same 55 replies.
- The language server, job helper, debugger and MCP server ship as sealed binary payloads. The installed Realize interpreter runs them. The package keeps the host executable unchanged.
- Launchers check for the matching runtime and required programs. The updater checks the package before switching the current installation. The previous updater can install this package.

## Installation

Download both archives and their SHA-256 files. Use a fresh directory. On Linux x86-64 run

```sh
sha256sum -c entaxis-0.7.1-x86_64-unknown-linux-gnu.tar.gz.sha256
sha256sum -c entaxis-dev-tools-0.5.0.tar.gz.sha256
tar xzf entaxis-0.7.1-x86_64-unknown-linux-gnu.tar.gz
tar xzf entaxis-dev-tools-0.5.0.tar.gz -C entaxis-0.7.1-x86_64-unknown-linux-gnu
```

Use the matching runtime archive for your platform. On macOS use `shasum -a 256 -c` to check the hashes. The tools require Core `fe169cab`, Realize `bd3c368a` and catalog `ce7eb8a0`.

See `entaxis-dev-tools/README.md` for editor setup. The VS Code extension is `entaxis-dev-tools/vscode/entaxis-vscode-0.5.0.vsix`.

## SHA-256

```text
3f65751b23ca442d1cad6c3d052545631d81cde38c0e75d4d2ddab7871e46581  entaxis-dev-tools-0.5.0.tar.gz
```
