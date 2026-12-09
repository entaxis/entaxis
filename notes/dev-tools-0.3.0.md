The second release of the developer tools of entaxis:systems/1: the language server, the
scenario debugger, the MCP server, the Claude Code plugin, the VS Code extension and the Helix
configuration. Still for entaxis 0.4.0, still one archive for Linux and macOS with no binary:
unpack it into an unpacked entaxis 0.4.0 release, beside its `bin/` and `systems/`.

## Highlights

- **Faster while you type.** A request the editor asked about a text that has changed since is
  answered "content modified" instead of being computed on the old text, and the server answers
  one queued request between reads. Measured in VS Code while typing in a 3,500-line file: a
  completion's median wait went from 2.5 s to 0.45 s. The start indexes in a third of the work
  (3.4 s to 2.0 s with the catalog as workspace), and semantic tokens take a quarter of it.
- **Code lenses.** `N references` over each declaration and a system's operations, events and
  state entries, `extends X` over a system that inherits, opened in the editor's peek view.
  Reference counts are on by default (`entaxis.lenses.references`), implementation counts off
  (`entaxis.lenses.implementations`).
- **The language's tools in the editor.** On a scenario: its trace, each step's changed state
  shown after the step. On a function: its examples filled with its results. On a declaration:
  its provenance, quality set, lowered document or a composition's diagram, opened as a document.
  On an auto-wired system: the links it derives, pinned by a quick fix.
- **More on save.** A failing function example is an error on its own `case`, with a fix that
  accepts the value it gave. A file the printer would change gets a hint and "Format the file".
  A scenario gets the expects of what each of its steps changed, as a quick fix.

## Changes since 0.2.0

- Completion after `via` and `deliver` names the systems and the parts' events and operations;
  every list keeps the server's order. Hover of a source a declaration cites and of a domain an
  attribute names.
- Renaming a package's root file renames the directory of its parts in the same edit, in editors
  that rename directories in a workspace edit (VS Code and Helix do).
- A file's problems are listed in the order of their places.
- MCP: `derive_suite` with `apply: true` writes the derived scenarios a system lacks into its file
  in the text syntax, each with the expects of what its steps changed. The tools can write in up
  to four directories named at launch: `ENTAXIS_LSP_WORKSPACE` takes them separated by `:`, the
  plugin's setting `workspaces` adds them. `format` names the doc lines the printer would drop.
- Plugin: a skill `components` on designing components that stay pluggable, fail closed, are
  typed, measured and checkable within a time budget; the traps of the language in the
  `language` skill; the cost of a spec as a measure in the `verify` skill.
- The MCP server's and the eval harness's tests now kill all but two of their mutants.

## Install

```
tar xzf entaxis-0.4.0-<target>.tar.gz
tar xzf entaxis-dev-tools-0.3.0.tar.gz -C entaxis-0.4.0-<target>
```

Then follow `entaxis-dev-tools/README.md` for your editor. A VS Code user installs
`vscode/entaxis-vscode-0.3.0.vsix` over the earlier extension.

## Known and open

- Linux and macOS only; the launchers were not run on a Mac.
- The checks on save need `timeout` on `PATH`.
- A problem's code carries no link to the format document: the document is not published.
- No pull diagnostics: a server that pulls and pushes shows every problem twice in VS Code.
- The language server and the debugger work in the first workspace directory only.
