The developer tools of entaxis:systems/1, released for the first time: a language server for
`.spec` files, a scenario debugger, an MCP server for agents, a Claude Code plugin, a VS Code
extension and the Helix configuration. They are written in entaxis:systems/1 and run on the
interpreter of entaxis 0.4.0.

One archive for Linux and macOS, 1.2 MB. It holds no binary: unpack it into an unpacked entaxis
0.4.0 release, beside its `bin/` and `systems/`.

## Highlights

- **An editor that knows the language.** Problems as you type and, once typing pauses, every
  problem of the world with your unsaved texts laid over the files; completion, hover,
  signature help, definition, references and rename across packages, the type and call
  hierarchies, semantic tokens, inlay hints, formatting by the language's own printer.
- **The language's tools on save.** Saving a file model-checks its systems' properties, derives
  the scenarios their declarations oblige and runs the scenarios, beside the editor: a violated
  property, an unreached target or a failing expectation is a problem on its line, with quick
  fixes that write the counterexample or the derived scenarios into the file.
- **A debugger for scenarios.** Step through a scenario forward and back, stop on a step or on
  a failing expectation, read the state, the step's arguments and events, and evaluate
  expressions at a step.
- **Tools for agents.** `entaxis-dev-mcp` gives an agent 44 tools over the language: its
  documentation, queries, simulation, model checking, mutation testing, diagrams, refactorings
  and edits of declarations. The Claude Code plugin brings the MCP server, the language server
  and skills for writing, verifying and navigating `.spec` code.

## What is in it

- `lsp/bin/entaxis-lsp`: the language server (Language Server Protocol 3.17, standard input and
  output). Any editor with an LSP client can start it.
- `lsp/bin/entaxis-dap`: the scenario debugger (Debug Adapter Protocol).
- `mcp/bin/entaxis-dev-mcp`: the MCP server (stdio).
- `plugin/`: the Claude Code plugin `entaxis` and its local marketplace.
- `vscode/entaxis-vscode-0.2.0.vsix`: the VS Code extension (grammar, language configuration,
  the language client, a Testing view of scenarios, properties and examples, the debugger,
  the MCP server offered to VS Code's agent).
- `editors/helix/`: a tree-sitter grammar, its highlight and injection queries and the
  `languages.toml` entries of the server and the debugger.
- `README.md`: how to set up each editor.

## The language server

- Text: incremental sync, UTF-8, UTF-16 and UTF-32 columns, work done progress.
- Problems: a text that does not read at once; the world check of the open texts once typing
  pauses (300 ms by default); hints of a `use` that names nothing, faded where the editor can;
  related places; the checks on save above, each command bounded in time.
- Reading: semantic tokens (full, range, delta), outline, folding, selection ranges, document
  links (URLs, a name declared in the file, `format § n`), colours, linked editing of tags,
  highlight of a name's uses in its scope, hover, inlay hints (parameter names, what a system
  inherits), monikers.
- Navigation: definition, declaration, type definition, implementation, references, workspace
  symbols (fuzzy), the type and call hierarchies; what a system inherits through `extends` and
  mixins is followed.
- Writing: completion (keywords where the grammar allows them, names in scope, members,
  declarations of other packages with their `use` added, attribute keys, declaration
  templates), signature help, rename across packages and in property formulas, rename of a
  package with its file, formatting of a document or a range, on-type indentation.
- Fixes and refactors: add a summary, drop or add a `use`, create a missing function, a layer
  line against its zone, an if chain to a match, inline a let, move a declaration to another
  package, accept a measured value, open a counterexample as a scenario, write the derived
  scenarios; mutation testing of a system on request, each surviving mutant on the rule it
  changed; the verify of the uncommitted change against HEAD (semantic diff, score, checks, the
  tests it reaches).
- Workspace: workspace folders added and removed, files created, renamed and deleted,
  `.entaxis-ignore`, world manifests; settings `checks.onSave`, `check.quietMs`,
  `check.onType`.

## Install

```
tar xzf entaxis-0.4.0-<target>.tar.gz
tar xzf entaxis-dev-tools-0.2.0.tar.gz -C entaxis-0.4.0-<target>
```

Then follow `entaxis-dev-tools/README.md` for your editor: Helix (`languages.toml` and the
grammar), VS Code (install the `.vsix` and set `entaxis.server.command` to the unpacked
`lsp/bin/entaxis-lsp`), Claude Code (`claude --plugin-dir <dir>/entaxis-dev-tools/plugin`), or
any LSP client. On macOS, clear the quarantine flag of a browser download once:
`xattr -dr com.apple.quarantine entaxis-0.4.0-aarch64-apple-darwin`.

The launchers check that the entaxis release they are unpacked into is 0.4.0 (core `fbd70c0a`,
catalog `fdfd9d68`) and say so, through the editor, when it is not.

## Known and open

- Linux and macOS only: the launchers are shell scripts, and entaxis has no Windows release.
- The checks on save need `timeout` on `PATH` (Linux has it; macOS has it as `gtimeout` from
  coreutils): without it they are off.
- A problem's code carries no link to the format document in this release: the document is
  not published.
- Helix shows no semantic tokens and no code lenses (its own limits); its highlighting is the
  tree-sitter grammar, and every action of a code lens is also a code action.
- Most features were tried in VS Code 1.105.1 and 1.149.0 and in Helix 25.07.1 on Linux; inlay
  hints, file operations, workspace folders, progress, range and on-type formatting so far only
  by the tools' own protocol tests. The launchers were not run on a Mac.
