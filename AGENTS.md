# entaxis

The release repository: binary releases of `entaxis-systems` and what a release lays out beside
them (the owner, 2026-12-05: "the embedding ... should happen in the release repo where we
release the tooling. So core is just the language tooling").

## Layout

- `embedded/`: the published schemas the validators check written artifacts against (core
  `src/validators.rs`): the JSON Schema metaschemas (draft-07, 2019-09, 2020-12), the OpenAPI
  schemas (3.0, 3.1), the AsyncAPI schemas (2.6.0, 3.0.0) and the Kubernetes 1.31 subset, fetched
  2026-12-02 (sources and licences: the module doc of core `src/validators.rs`).
- `Taskfile.yml`: the release, from the checkouts beside this one (`../core`, `../systems`,
  `../ui`; `ENTAXIS_CORE`, `ENTAXIS_SYSTEMS`, `ENTAXIS_UI` name others), each at a commit:
  - `task binaries`: `entaxis-systems` and `entaxis-realize` of the core commit, the commit
    stamped (`ENTAXIS_BUILD_COMMIT`). A release build (`ENTAXIS_RELEASE_BUILD=1`, core 4d03596b)
    with `--remap-path-prefix=$HOME=/build`: it fails when a binary names a path under `$HOME`.
    RUSTFLAGS also holds `-Cllvm-args=-use-source-filename-for-promoted-locals`, the flag of
    core's `.cargo/config.toml` (which a build with RUSTFLAGS set does not read): core's
    `verification/perf/symbol-order.txt` names functions as that flag names them.
    Through slot the build runs on a node; bring the binaries back with
    `slot --fetch target/release/entaxis-systems --fetch target/release/entaxis-realize`.
  - `task check`: the gate; the binary is of the core commit as committed, and the catalog
    checks clean with it.
  - `task build`: `dist/entaxis-<version>-<target>/` and its `.tar.gz` with a `.sha256`.
  - `task smoke`: the archive unpacked where no checkout is beside it answers its version, a
    package that uses the standard library, the catalog, and a schema. It unpacks into
    `dist/smoke.*`, never `/tmp`, and removes it.
  - `task publish`: tags this repository's commit `v<version>+core.<sha>.systems.<sha>`, pushes
    the tag and publishes the archive as the GitHub release of that tag.

## A release

```
bin/        entaxis-systems, entaxis-realize
systems/    specs/ (the zones pillars, std, domains, vendors, brands, examples), docs/gaps.yaml (its gap log, nothing else of docs/) of the systems commit
ui/         page/ (the live page), ui-kit/ (the web assets of ui-kit) of the ui commit
entaxis/    embedded/ of this repository's commit
release.json  version, target, tag and the commits of core, systems, ui and this repository
```

Core embeds nothing and finds each beside `bin/`: the library in `systems/`
(`loadsnap::stdlib_dir`), the page and the schemas in `ui/` and `entaxis/`
(`provided::release_root`). The layout mirrors the checkouts, so a path a package names to
another checkout (`../../../ui/ui-kit/` from `systems/specs/domains/`) holds in a release too.

## Rules

- No credential, no personal name, no source of the language in this repository: it is public.
- A release is built from commits only (`task committed`); `dist/` is not committed.
