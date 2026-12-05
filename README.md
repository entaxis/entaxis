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
