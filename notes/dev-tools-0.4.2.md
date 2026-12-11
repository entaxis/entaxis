The developer tools of entaxis:systems/1 for entaxis 0.5.1: they follow the fixes of 0.5.1, and add
an MCP mode that offers only the tools that change no file. Unpack it into an unpacked entaxis 0.5.1
release, beside its `bin/` and `systems/`; it refuses any other entaxis release.

## Highlights

- **For entaxis 0.5.1.** `fmt` of 0.5.1 keeps the `///` lines of enum values and struct fields, so
  Format Document, `:format` and MCP `format` now format such files; with 0.5.0 they refused
  them, naming the lines. A package under the catalog's `drivers/` has layer `vendor`, and
  completion offers it only where a file's layer may use it.
- **A read-only MCP server.** `ENTAXIS_DEV_MCP_TOOLS=read-only` offers the 32 tools that change no
  file. `tools/list` leaves out the 12 that can write (rename, apply_action, format, derive_suite,
  suggest, accept_expects, pin_wiring, insert, replace, remove, move, create_file), and a call of one
  is refused as an unknown tool is (-32602). Unset, empty or `all` offers all 44. Any other value is
  taken as `read-only`, and the launcher says so on standard error.
- **Completion in scenarios.** After `measures.` the system's measures, after `bound.` the keys the
  scenario's steps bind before the cursor, after `result.` in a step's expect the keys of the record
  its operation returns.

## Changes since 0.4.1

- `tools/upgrade` says what is installed once: 0.4.1 printed the version twice
  (`entaxis 0.5.00.5.0`).
- The catalog's gap log (`systems/docs/gaps.yaml`) is read by six vendor packages' stand-ins; a
  checkout's pinned catalog now holds it too, as a release does.

## Install

```
tar xzf entaxis-0.5.1-<target>.tar.gz
tar xzf entaxis-dev-tools-0.4.2.tar.gz -C entaxis-0.5.1-<target>
```

Or, from an unpacked 0.4.1: `entaxis-dev-tools/tools/upgrade`, which installs entaxis 0.5.1 with
it. Then follow `entaxis-dev-tools/README.md` for your editor. A VS Code user installs
`vscode/entaxis-vscode-0.4.2.vsix` over the earlier extension (`tools/upgrade` does that itself
when `code` is on `PATH`).
