# Entaxis Spec 0.2.0 for Linux x86-64

`spec` checks a model, prints its declarations and simulates a scenario on your computer.
This release reads more of `systems 2`, finds more mistakes before a run, and simulates a
system whose parts run in different places. The archive includes a three-step seat
reservation example.

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.2.0/entaxis-spec-0.2.0-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-v0.2.0/entaxis-spec-0.2.0-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-0.2.0-x86_64-unknown-linux-musl.tar.gz.sha256
tar -xzf entaxis-spec-0.2.0-x86_64-unknown-linux-musl.tar.gz
cd entaxis-spec-0.2.0-x86_64-unknown-linux-musl
sha256sum --check SHA256SUMS
bin/spec check --json examples/seats.spec
bin/spec model --v2 examples/seats.spec
bin/spec sim examples/seats.spec --member Seats/matinee
```

Look for three steps. The number of bookings moves from 2 to 1 to 3.

A model that 0.1.0 accepts can be refused by this release, and a run can end otherwise. The
next three sections say where. Run `check` and your scenarios once before you replace 0.1.0.

## Mistakes that `check` finds now

0.1.0 passes a model with one of these. The code of the message stands in brackets.

- An attribute that does not exist (`unknown-attribute`). A misspelled `#[rules]` lost the
  rules of its type without a message.
- A reaction, a delivery or a route that reads a field its event does not declare
  (`unknown-field`).
- A list with the same element twice where a `Set` is wanted, and a value of the wrong type
  that an event gives to an input or that a condition compares (`type-mismatch`).
- A function with the name of a built-in function. Some calls reached the built-in.
- `use` of a package that no file declares (`unknown-package`).
- A type rule on an alias of a list, a map or a struct. Put the rule on the struct or on an
  alias of a number or a text.
- Parents that give the same event, port, part or link differently (`parent-conflict`). The
  later parent won without a message.
- A delivery to a keyed part without its key (`no-key`), and a reaction that hands a key to
  an operation that does not compare it (`bad-reaction`).
- A contract that does not name the refusals which the type rules of an input can give.
- A text operation on octets that the model built itself (`octets-read-as-text`).
- A chain of more than 1,024 branches (`too-deep`).
- A route with a status outside 200 to 599, and an exploration that names an operation or an
  input that is not there.
- More instances of a system than its `#[at_most(n)]` allows (`too-many-instances`). 0.1.0
  refused the attribute itself.

A type whose short name has a second reading gets the warning `hidden-name`.

## Runs that can end otherwise

- A type rule holds for every written value, also inside a map, a list or a record. The
  command is refused with the reason of the rule. 0.1.0 wrote the value.
- A number that is not whole is refused `shape` where an `Int` is written, emitted or
  answered.
- A member that a value lacks is unknown where no type declares it. A guard no longer decides
  on it, and a command that writes it stops with `unknown-update`. Write `complete(v).k` where
  the missing member is to be `null`, and `known(v.k)` to ask whether it is there.
- A state field typed `Set` holds each element once.
- `str(8 / 2)` is `"4"` and `str(2.0)` is `"2"`. Both had a point.
- A map takes its keys in the kind that its type declares, so a map of texts holds `"7"` and
  not `7`.
- A text beside a decimal is read as that decimal: `0.40 == "0.4"` is true. Any other text
  there stops the run.
- A duration and an instant can be below zero. 0.1.0 ended the run there.
- An `init` wins over the default of a field.
- Invariants and guarantees are judged after the automatic operations that a command made due.
- The follow-up of every accepted operation runs, that of a reaction and of a delivery too.
- A measure over the clock is sampled between two instants as well. The largest value of a
  curve came out as the value at one of its ends.
- `#[lose(rows.a)]` loses the row `a` alone, and not `a.b` beside it.
- A member that ends and is made again under its key counts its firings from zero.

The model of a unit gets another digest where one of these changes its types or defaults.

## New

- A scenario of a system with a `placement` runs. A line of the trace names the message that
  crossed from one unit to another. `#[lose(unit)]` ends a unit during a step, `#[deploy(unit)]`
  replaces one, and `#[faults([…])]` on the scenario drops, doubles, delays, reorders or breaks
  messages. `deploys` holds the figures of a replacement.
- A scenario can say what the other end of a required port holds, with `linked` in `given`.
- The type `json`.
- `declared_default(System.params.name)` reads the declared default of a parameter.
- `sorted` and other built-in functions that read a list or a map take members of an enum in
  it.
- An instant or a duration can be the key of a map. It is the same key as its number of
  seconds.
- `idiv` of a duration by a whole number is an `Int` of whole seconds.
- `per <expression>` in the fairness of a property.
- `confine.sandbox` takes `work`, the one folder that a started program may write, and
  `network`. `confine.locks` names the files that a system may lock.
- A world may name a `.toml` file.
- `model` and `sim` take `--gaps` like `check`, and the manifest of a `spec 0.3` project can
  name the file with `gaps`.
- `model` prints a unit in which one declaration has an error. It leaves out what reaches that
  declaration and names it on standard error.
- A syntax error names the place of the mistake and the bracket that is still open. It could
  name a word many lines above.

## Known limit

`check` doubles its time with each line of a chain of `let`s in which every line reads the one
before it twice, once inside `merge` or `put`:

```text
let b = if(a.d != 0, a, merge(a, {n: a.n + 1}));
```

20 such lines take about 2 seconds, and 0.1.0 checks them at once. Put a part of the chain into
a function of its own until the next release.

## Scope

- Sources are `systems 2` and `spec 0.3` files you trust. `spec 0.1` files are read as before,
  and every `require` in them is judged at every instance of its type. Only the standard
  declarations are built in.
- The version 2 model export is a draft and may change between releases. Keep your sources.
- A secret value comes from a local test file. The CLI rejects it on the command line.
- Builds, deployment, external libraries, plugins and the catalog are not in this release.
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

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The compiler source is not published.

## Compiler revision and archive SHA-256

```text
e194544c4a7a37b0563c4de4b7ffe24c77665d9a  compiler
37c03e1986ddc08a78a29527b2851bb5e3f52317a2a9332b456bc9d8386aedb3  entaxis-spec-0.2.0-x86_64-unknown-linux-musl.tar.gz
```
