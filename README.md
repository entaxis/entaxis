# entaxis

Binary releases of `entaxis-systems`, the command line of the entaxis:systems/1 language, with
its standard library and its catalog of packages.

The source is not published. Each release is built from one commit of the language and one
commit of the catalog that passed their checks together; its `release.json` names both, and
`entaxis-systems --version` names the language's.

A release is one archive for one target. Unpack it and run `bin/entaxis-systems`: the standard
library and the catalog (`systems/`), the live page of `entaxis-systems serve` (`ui/page/`) and
the published schemas `entaxis-realize validate` checks against (`entaxis/embedded/`) come with
it.

`embedded/` holds those schemas: the JSON Schema, OpenAPI and AsyncAPI metaschemas and a
Kubernetes 1.31 subset.

## Install on macOS

The `aarch64-apple-darwin` archive is for a Mac with Apple Silicon (M1 or later) and macOS 13
or later. Download it with the GitHub command line:

```
gh release download -R entaxis/entaxis -p '*-aarch64-apple-darwin.tar.gz*'
shasum -a 256 -c entaxis-*-aarch64-apple-darwin.tar.gz.sha256
tar xzf entaxis-*-aarch64-apple-darwin.tar.gz
```

or with curl, where `<version>` is the release's version (such as `0.3.0`):

```
curl -fLO https://github.com/entaxis/entaxis/releases/latest/download/entaxis-<version>-aarch64-apple-darwin.tar.gz
tar xzf entaxis-<version>-aarch64-apple-darwin.tar.gz
```

The binaries are signed ad hoc but not notarized. macOS quarantines an archive downloaded in a
browser and refuses to start its binaries. To clear that once:

```
xattr -dr com.apple.quarantine entaxis-<version>-aarch64-apple-darwin
```

Then run it:

```
entaxis-<version>-aarch64-apple-darwin/bin/entaxis-systems --help
```
