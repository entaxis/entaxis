/// Inputs for the installed driver. The Books project and the Shelf owner come from the add-on.
package ui-fixtures;
layer world;
use html, ui-native;

/// Disposable projects for the native checks.
domain fixtures;

/// The served check uses the installed inline owner with its empty initial state.
struct Project {
    flow: String,
    journey: String,
    stateful: Fixture,
}

/// Select the isolated service fixture.
struct Fixture {
    fixture: String,
}

/// A browser check can only write to its own disposable project directory.
#[domain(fixtures)]
system Examples {
    state {
        files: Map<String, String> = {};
    }

    let shelf: Project = {flow: "entaxis-ui-inline/Review", journey: "run", stateful: {fixture: "shelf"}};

    operation prepare() {
        update {
            files: {
                "sample/index.html": Disclosure(),
                "shelf/entaxis.ui.json": to_json(let.shelf),
                "inspect.json": to_json({}),
                "verify.json": to_json(verification()),
            },
        }
    }

    scenario publish {
        step prepare();
        expect {
            len(state.files) == 4;
            contains(state.files["sample/index.html"], "Books");
            parse_document(state.files["shelf/entaxis.ui.json"]) == let.shelf;
            parse_document(state.files["verify.json"]) == verification();
            parse_document(state.files["inspect.json"]) == {};
        }
    }
}

/// Exercise native keyboard disclosure without an application driver or stylesheet.
component Disclosure() {
    <doctype />
    <html lang="en">
      <head>
        <title>Books</title>
      </head>
      <body>
        <main>
          <details>
            <summary>
              <h1>Books</h1>
            </summary>
            <p>One</p>
          </details>
        </main>
      </body>
    </html>
}
