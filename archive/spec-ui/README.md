# Entaxis Spec UI for Linux x86-64

`bin/spec-ui` adds web pages to Entaxis Spec. It reads screens written in JSX, and it writes the
HTML, the style and the script of each page. It carries the unit `ui`, which describes a page, and
a kit of components. `spec` runs it as a plugin. It runs locally and needs no account and no
toolchain. `spec-ui --help` names what you can run yourself.

## Build a page

Unpack the archive of Entaxis Spec for the same target into the same directory. From that
directory put both programs on your `PATH`:

```sh
export PATH="$PWD/$(ls -d entaxis-spec-ui-*/bin):$PATH"
export PATH="$PWD/$(ls -d entaxis-spec-[0-9]*/bin):$PATH"
cd entaxis-spec-ui-*/examples/shelf
```

The example is a reading list: `screens/Shelf.jsx` is its screen, `page.spec` declares the page,
and `.spec` is the manifest of the project. Take the unit and the kit out of the program, install
the unit, and read the kit and the screen:

```sh
spec-ui source build/ui
spec install build/ui/.model
spec read jsx build/ui/kit --with build/ui/.model --option package=ui::kit --out build/kit
spec read jsx screens --with build/ui/.model --with build/kit --option package=shelf --out build/screens
```

`spec install` prints the digest that the manifest names in `Dependency`. Then check the project
and build the page:

```sh
spec check
spec build --target ui-web
```

`spec check` ends with `0 errors`. Its three warnings `hidden-name` are about names of the unit `ui`:
your project needs no change for them.

Open `out/ui-web/index.html`. Change a title in `screens/Shelf.jsx`, read the screens again and
build. The kit in `build/ui/kit` shows each component with its arguments and a line about its use.

## Scope

Sources are `spec 0.3`. A page that runs a program in the browser needs a build of `spec-ui` that
this archive does not hold. Use trusted projects: the program reads and writes files on the
computer that runs it. Projects of Entaxis UI 0.6 keep their released tools.

## Check the files

```sh
sha256sum --check SHA256SUMS
```

`release.json` identifies this build. The source of `spec-ui` is at
<https://github.com/entaxis/entaxis-ui>. The released Entaxis artifacts are licensed under
Apache License 2.0. See `LICENSE` and the notices in `licenses/` for the terms and attributions of
bundled software.
