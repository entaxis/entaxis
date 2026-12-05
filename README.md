# entaxis

Binary releases of `entaxis-systems`, the command line of the entaxis:systems/1 language, with
its standard library and its catalog of packages built in.

The source is not published. Each release is built from one commit of the language and one
commit of the catalog that passed their checks together; `entaxis-systems --version` names both.

There is no release yet.

`embedded/` holds the published schemas a release builds in: the JSON Schema, OpenAPI and
AsyncAPI metaschemas and a Kubernetes 1.31 subset, which `entaxis-realize validate` checks
written artifacts against.
