# Entaxis Spec 0.4.7 for Linux x86-64

`spec` is distributed with six public commands: `build`, `check`, `install`, `model`, `read`, and
`sim` — check a model, print its declarations, simulate a scenario, install packages, and read
and build with plugins.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.7/entaxis-spec-0.4.7-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.4.7/entaxis-spec-0.4.7-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.4.7-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.4.7-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.4.7-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## Highlights and behavior changes since 0.4.6

- **Native multi-service `LocalDockerCompose` (`spec build --compose`, `#28`):**
  - Added `std::build::ComposeDeployment`, `ComposeService`, `ComposeNetwork`, and `ComposeServiceNetwork` supporting hardened Linux container controls (`entrypoint`, `command`, `user`, `pull_policy`, `hostname`, `dns`, `tmpfs`, `profiles`, `read_only`, `cap_drop`, `security_opt`), TCP/UDP port ranges, bind mounts, `network_mode` (`none`, `host`, `service:<name>`), `internal: true` IPAM bridges with `driver_opts` and per-service aliases/IPv4 addresses, conditional `depends_on` (`service_started` / `service_healthy` / `service_completed_successfully`), local `.tar` image loads, and configurable healthchecks including `["NONE"]` / `health_disable`.
  - Exposed consistently via `spec build --compose [PATH]... [--model FILE] [--out DIR]` directly from checked `.spec` declarations (or JSON via `--model`) with zero simulation dependency.
- **Native placement projection & resolved file closure (`#48`, `#51`):**
  - `spec model --placement <SYSTEM> <PATH>...` projects checked `systems 2` placement declarations directly into canonical `entaxis:systems-placement/1` JSON (`pkg/System` slash-form names and lowercase primitive param types for `HelmTree` and synthesis targets).
  - `spec model --files <PATH>...` prints the sorted resolved `.spec` file closure of a checked unit.
- **Fail-closed transactional command audit journal on served `Api` (`#40`):**
  - `Api api { journal: true; }` stages ordered `#journal:<012d>` entries and `#journal:seq` atomically inside `RecordStore` `rec_commit` batches (write-only by default; zero `bindings.json` schema changes).
  - Opt-in `journal_callers: ["role"]` explicitly gates `GET /_journal[?after=N]` behind verified caller authentication (`401 unauthenticated` / `403 not-granted`), validated by full CIR verification tests.
- **Closed finite capability sets for native media (`#41`, `#46`):**
  - `media_play.prompt` accepts closed payload-free enums and finite `if`/`match`/`let` string literal sets while still refusing open `String` expressions.
  - `media_accept`/`media_offer` `codecs` accept checked finite literal subsets (`if`/`match`/`let`/`append`/`concat`), computing the exact static union grant without duplicating operations or weakening startup grants.
- **Test discovery, partitioning, observation measures, and derivation polish (`#16`, `#49`, `#53`, `#54`, `#55`, `#56`):**
  - `spec test` / `spec test --list` now recursively discover nested `.spec` files without requiring top-level `.world.spec` files, retain inherited properties/scenarios on reached child systems, climb past intermediate grouping directories to the repository `.git` root (`unit_of::source_tree`), and support `--exclude-file`, `--case-file`, and O(1) `HashSet` exact case filtering.
  - `spec measure` adds observation-only `--observe` and dated external recording flags (`--context`, `--at`, `--record`) while preserving strict default ratchet checks.
  - `spec derive` (`project_value`) supports nested `Value::Record` and payload-bearing `Value::Member` in `explore.start` while strictly refusing `Value::Secret`.
- **Updated `entaxis-host` pin (`b20e8783976d9c6f4541871c263d831fdd983726`):**
  - Includes cooperating single-IP unprivileged filter witnesses (`--peer` / `--allow-relay`, `#44`), `adr-0420` private trusted-network/VPN container boundary documentation, `postgresql` provider coverage in `deployment_refuses_clear_payload`, and `Release::supports_publish_telephone_event()` startup diagnostics for `rtpengine < mr26.3.1.8`.

## Checksums

```text
bd437cf11cef05ea41d7b1527199cb2b1535c015  compiler
ced000eac515335ac6842fd972db39e742318c4720d579a5e2113cb09bf5a45f  bin/spec
dd0030987badeadccfcdd9c68b25ddc87a64ef37d3ea61261460ba463e37d96d  entaxis-spec-0.4.7-x86_64-unknown-linux-musl.tar.gz
```
