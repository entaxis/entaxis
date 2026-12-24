# Entaxis Spec 0.3.0 for Linux x86-64

`spec` checks a model, prints its declarations and simulates a scenario on your computer. This
release also installs packages of your own, and it reads and builds with plugins. Entaxis Spec UI
is such a plugin, released on its own. It writes web pages from screens.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.3.0/entaxis-spec-0.3.0-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.3.0/entaxis-spec-0.3.0-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.3.0-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.3.0-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.3.0-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

## New commands

- `spec install <directory>` copies the files of a package into the install location and prints
  the digest that names them. A project takes the package by that digest, in a `Dependency` of its
  manifest.
- `spec read <reader> <input> --out <directory>` runs a reader plugin over files of another format
  and writes them as `.spec` units, once they check.
- `spec build` runs the writer plugins that a `Build` names and writes their files. `--check`
  writes nothing and compares.

A plugin is a program on your computer that the manifest of your project declares as a `Plugin`.
Declare only programs you trust.

## Mistakes that `check` finds now

0.2.0 passes a model with this one. The code of the message stands in brackets.

- An instance of an abstract system (`abstract-system`): `instance one { system: Basket; }` where
  `Basket` is `#[abstract(true)]`. Name a system that extends it.

## Runs that can end otherwise

- An index that its value cannot take stops the run with `bad-argument`:
  `cannot index [1,2] with "x"`. This is a list or a text with a key that is a text or a number
  it does not take, and `null` with a number. 0.2.0 gave unknown there, so a guard refused the
  command and `default(xs["x"], 5)` was 5. `default` and `known` do not catch the stop. Ask for
  the kind of the key or of the value before the index. `null["a"]` and a key that a map lacks
  read as before.

## New in the language

- The name of a struct, where a list stands, is the list of its declared records in the order of
  their declaration: `count(Gap, |g| g.open)`, `map(Gap, |g| g.id)`, `len(Gap)`. A scenario reads
  them too. The exported model has one more kind of expression for it,
  `{"kind": "instances", "type": "Gap"}`.
- The known limit of 0.2.0 is gone: `check` no longer doubles its work with each line of a chain
  of `let`s.

## Known limit

`check` passes a read of a part that names something the part's system does not declare, as
`parts.service.mised`. The value is unknown in every run, so a guard over it refuses the command.
The next release refuses the name. 0.2.0 has the same limit.

## Scope

- Sources are `systems 2` and `spec 0.3` files you trust. `spec 0.1` files are read as before,
  and every `require` in them is judged at every instance of its type. Only the standard
  declarations are built in.
- `spec build` makes no program in a language. A `Build` with the target Go, Rust or Cir is
  refused `public-target`, and one with libraries `public-library`.
- `spec read` has no reader of its own: `standard` and `cir-slice` are refused `public-reader`.
- `spec test`, `spec fmt`, `spec routes` and `spec upgrade` are not in this release.
- Deployment, external libraries, check plugins and the catalog are not in this release. A library
  other than `std` is refused in `check`, `model` and `sim` too.
- The version 2 model export is a draft and may change between releases. Keep your sources.
- A secret value comes from a local test file. The CLI rejects it on the command line.
- Entaxis 0.7.5 stays the release for `entaxis:systems/1` and is the one marked latest.

## Forms of `systems 2` that this release refuses

`check` names each of these forms at its place in the source. A declaration that no system
reaches gets the warning `unreached` when the files form one unit.

- Realization: `primitive`, `remote`.
- Consumption: `consumable`, `#[consumes]`, `#[on_behalf_of]`, the members `work`, `costs`,
  `consumes` and `capacity` of a system, a budget, and a read such as `measures["cost.total"]`.
- Measures: a `measure` member of a system. Write an instance of `std::measure::Measure`.
- Composition and calls: `composition` read as a value, `#[call]` on a step, the envelope of a
  call (`actor`, `on_behalf_of`, `reason`, `corr`), `valid_when`.
- Continuous time: `#[coupling]` on a link, `#[zeno]`, and an automatic operation whose guard
  needs a moment inside a step.
- Runs that compare: an objective, `#[outside]`.
- Parameters: `#[choices]` on a parameter that is a list.
- Scenarios: a step that expects the refusal `shape` and gives an input that the operation does
  not have.
- Records of a struct: a field behind the name (`Gap.id`; write `map(Gap, |g| g.id)`), the name of
  a generic struct, the name of a system, and the name of a struct of the standard library.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
c31c16068f4f5c495fbb89d1629f094e530e1fb5  compiler
bfc800f17056272b8ab44e82fbf5ec8f3c21f37aab6c599d1563469f8576196e  entaxis-spec-0.3.0-x86_64-unknown-linux-musl.tar.gz
```
