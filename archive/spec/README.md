# Entaxis Spec for Linux x86-64

Run `bin/spec` from the unpacked directory on Linux x86-64.
The program checks source files, prints models and simulates scenarios. It installs packages
of your own, and it reads and builds with the plugins that your project declares.
It runs locally. No account or toolchain is required.

## Try a reservation

Three seats are available. Reserve two, cancel one, then book the last two.

```sh
bin/spec --version --json
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

The check prints a digest and an empty diagnostics list. The model describes
the seats, operations and scenario. The simulation writes one JSON record per
step. Follow `set.booked` through `2`, `1` and `3`. Change the last reservation
to one seat and run the scenario again to see the failed expectation.

## Replay the example from its saved model

```sh
bin/spec model --v2 examples/seats.spec > seats.json
bin/spec sim --member Seats/matinee --v2 seats.json
```

The saved model gives the same three steps. Keep the original sources.
The model format is a draft and may change between versions. Use trusted
projects. File inputs are read on the computer running the CLI.

## Scope

The CLI supports `systems 2` and `spec 0.3` sources. Only standard declarations
are built in. Existing `entaxis:systems/1` projects keep their released tools.

`bin/spec install` copies the packages of a directory on your computer. `bin/spec read` runs
a reader plugin and `bin/spec build` a writer plugin. A plugin is a program that runs on your
computer: declare only programs you trust. Entaxis Spec UI is one, released on its own; it
reads screens and writes web pages.

There is no package catalog, no build for a programming language, no deployment command and no
external library loader in this release.

## Check the files

```sh
sha256sum --check SHA256SUMS
```

`release.json` identifies this build. The released Entaxis artifacts are licensed
under Apache License 2.0. See `LICENSE` and the notices in `licenses/` for the
terms and attributions of bundled software.
