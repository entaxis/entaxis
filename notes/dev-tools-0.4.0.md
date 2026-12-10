The third release of the developer tools of entaxis:systems/1: the language server, the
scenario debugger, the MCP server, the Claude Code plugin, the VS Code extension and the Helix
configuration. The first for entaxis 0.5.0, the release built from the Zig port of the
language. Still one archive for Linux and macOS with no binary: unpack it into an unpacked
entaxis 0.5.0 release, beside its `bin/` and `systems/`. It refuses any other entaxis release.

## Highlights

- **Runs on entaxis 0.5.0.** The tools take the 0.5.0 binary and its catalog (systems `v0.5.0`).
  What they know of the language (keywords, productions, constructs and their fields, built-ins,
  commands) is generated from that release: the kernel as its binary answers it, its grammar
  and its reference.
- **Code links in a release.** A problem's code now links to its row of the reference's codes
  table, which the entaxis release ships (`docs/reference/`), and the MCP tools `format_section`
  and `examples` read the reference. Under 0.4.0 a release had no format document to link to.
- **Verify reads JSON.** Verify This Change reads `check --json` and `score --json` in place of
  their printed lines.
- **Smaller answers from the tools.** "Open the quality set" asks the expressions of one
  declaration (`exprs --decl`): 1 KB of JSON for a function where it read 230 KB for its package.
  Filling a function's examples calls it by its package's name, so two packages with a function of
  the same name no longer mix.
- **The catalog's drivers.** Packages under the catalog's new `drivers/` are found by name for
  `use`, definition and completion.

## Changes since 0.3.0

- The VS Code grammar no longer colours `yaml!` and `json!` blocks in YAML and JSON: entaxis
  0.5.0 refuses both blocks. `md!`, `css!` and `js!` bodies keep their languages.
- Completion lists the 220 built-in functions of 0.5.0 (208 in 0.4.0).
- The plugin's language references (grammar, constructs, built-ins, commands) are those of 0.5.0.
- The repository measures each server's own CPU time and peak memory over a fixed editor and
  agent session, and what stands between each server and a compiled program (`realize`).

## Install

```
tar xzf entaxis-0.5.0-<target>.tar.gz
tar xzf entaxis-dev-tools-0.4.0.tar.gz -C entaxis-0.5.0-<target>
```

Then follow `entaxis-dev-tools/README.md` for your editor. A VS Code user installs
`vscode/entaxis-vscode-0.4.0.vsix` over the earlier extension.

## Known and open

- A `format § <number>` in a spec links nothing: the 0.5.0 reference does not number its sections
  that way.
- The checks on save read the failing examples of `test` from its printed lines: the JSON of
  0.5.0's `test` gives no line for an example written in an `#[examples(..)]` attribute.
- A package under `drivers/` loads as a domain package (0.5.0 gives that zone no layer yet).
- Completion after a scenario's `measures.`, `events.` or `bound.` offers nothing.
- A workspace that holds a copy of a catalog package shows only the check's ES003.
- Linux and macOS only; the launchers were not run on a Mac. The checks on save need `timeout`
  on `PATH`.
- The language server and the debugger work in the first workspace directory only.
