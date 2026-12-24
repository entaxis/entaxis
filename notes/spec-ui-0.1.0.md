# Entaxis Spec UI 0.1.0 for Linux x86-64

The first release of web pages for Entaxis Spec. `spec-ui` is a plugin of the `spec` command line.
It reads screens written in JSX and writes the HTML, the style and the script of each page. It
carries the unit `ui`, a kit of components, and the example of a reading list.

It needs Entaxis Spec OPEN-SPEC-VERSION for the same target:

```sh
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-vOPEN-SPEC-VERSION/entaxis-spec-OPEN-SPEC-VERSION-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-vOPEN-SPEC-VERSION/entaxis-spec-OPEN-SPEC-VERSION-x86_64-unknown-linux-musl.tar.gz.sha256
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-ui-v0.1.0/entaxis-spec-ui-0.1.0-x86_64-unknown-linux-musl.tar.gz
curl -fLO https://github.com/entaxis/entaxis/releases/download/spec-ui-v0.1.0/entaxis-spec-ui-0.1.0-x86_64-unknown-linux-musl.tar.gz.sha256
sha256sum --check entaxis-spec-*.sha256
tar -xzf entaxis-spec-OPEN-SPEC-VERSION-x86_64-unknown-linux-musl.tar.gz
tar -xzf entaxis-spec-ui-0.1.0-x86_64-unknown-linux-musl.tar.gz
```

`README.md` in the directory `entaxis-spec-ui-0.1.0-x86_64-unknown-linux-musl` builds the page of
the example from here.

## Scope

- Sources are `spec 0.3` files and JSX screens you trust.
- The kit is JSX with a declared header. `spec-ui source <directory>` writes it out, so you can
  read each component and take its arguments from there.
- A page that runs a program in the browser needs a build of `spec-ui` that this archive does
  not hold.
- Projects of Entaxis UI 0.6 keep their released tools. This release does not read them.

## License

The released artifacts are licensed under Apache License 2.0. The archive includes the license
and third-party notices. The source of `spec-ui` is at <https://github.com/entaxis/entaxis-ui>.

## Source revision and archive SHA-256

```text
OPEN-RELEASE-COMMIT  writer
OPEN-ARCHIVE-DIGEST  entaxis-spec-ui-0.1.0-x86_64-unknown-linux-musl.tar.gz
```
