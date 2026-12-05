# entaxis

The release repository: binary releases of `entaxis-systems` and what the release build embeds
(the owner, 2026-12-05: "the embedding ... should happen in the release repo where we release
the tooling. So core is just the language tooling").

## Layout

- `embedded/`: the published schemas the validators check written artifacts against (core
  `src/validators.rs`): the JSON Schema metaschemas (draft-07, 2019-09, 2020-12), the OpenAPI
  schemas (3.0, 3.1), the AsyncAPI schemas (2.6.0, 3.0.0) and the Kubernetes 1.31 subset, fetched
  2026-12-02 (sources and licences: the module doc of core `src/validators.rs`).

## How core reads them

- Core embeds nothing. It reads each file at run time through `src/provided.rs`: from this
  checkout (`ENTAXIS_RELEASE_DIR`, else `../entaxis` beside core), else from what the binary
  handed over with `provided::embed`.
- The release build embeds `embedded/` and `page/` of the ui checkout with `provided::embed`,
  keyed `entaxis/embedded/<path>` and `ui/page/<name>`. That build is not written yet.

## Rules

- No credential, no personal name, no source of the language in this repository: it is public.
