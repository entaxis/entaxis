/// Acceptance of an installed UI add-on using its own matching Entaxis runtime.
package ui-native;
layer world;

/// Browser evidence from disposable projects on the native runner.
domain browser;

/// A specific control in a path from the initial state.
struct Control {
    at: Int,
    kind: String,
}

/// A keyboard witness for one target in the model.
struct Witness {
    index: Int,
    state: Int,
    controls: List<Control>,
}

/// A visit in a seeded walk. Repeated states do not increase coverage.
struct Visit {
    at: Int,
    kind: String,
    state: Int,
}

/// The order of interactions and the build must survive Replay.
struct Sequence {
    build: String,
    trace: List<Witness>,
    walkTrace: List<List<Visit>>,
}

/// A stateful check may be replayed against a specific source revision.
struct Verification {
    stateful: Bool,
    colorScheme: String,
    replay: String?,
}

/// Start each independent check in the same color scheme.
fn verification() -> Verification {
    {stateful: true, colorScheme: "light"}
}

/// Identify a particular project build.
fn revision(value: String) -> Bool {
    matches_regex(value, "^[0-9a-f]{64}$")
}

/// A control can be within reach without scrolling. Missing evidence has no value.
fn measured_reach(reach: Int?) -> Bool {
    reach != null && type_of(reach) == "number" && reach >= 0 && floor(reach) == reach
}

examples measured_reach {
    case(null) => false;
    case(-1) => false;
    case(0) => true;
    case(24) => true;
}

/// Books has 72 distinct keyboard witnesses and 16 walks of 12 steps each.
fn full_sequence(sequence: Sequence) -> Bool {
    revision(sequence.build) && len(sequence.trace) == 72
        && all(
            sequence.trace,
            |w| len(w.controls) > 0
                && len(filter(sequence.trace, |other| other.index == w.index)) == 1,
        )
        && len(sequence.walkTrace) == 16
        && all(
            sequence.walkTrace,
            |walk| len(walk) == 12 && all(
                walk,
                |step| step.state >= 0 && step.state < 20 && step.at >= 0 && step.kind != "",
            ),
        )
}

/// An incomplete sequence or two witnesses for the same target cannot pass a release.
#[domain(browser)]
system Replay {
    let paths = map(
        range(72),
        |i| {index: i, state: 0, controls: [{at: i, kind: "ActionButton"}]},
    );
    let walks = map(
        range(16),
        |i| map(range(12), |step| {state: i, at: step, kind: "ActionButton"}),
    );
    let complete = {build: split(sha256("books"), ":")[1], trace: let.paths, walkTrace: let.walks};

    scenario coverage {
        expect {
            full_sequence(let.complete);
            !full_sequence(put(let.complete, "build", "stale"));
            !full_sequence(put(let.complete, "trace", slice(let.paths, 0, 71)));
            !full_sequence(put(let.complete, "trace", map(let.paths, |p| put(p, "index", 0))));
            !full_sequence(put(let.complete, "walkTrace", slice(let.walks, 1, 16)));
            !full_sequence(
                put(let.complete, "walkTrace", map(let.walks, |walk| slice(walk, 0, 11))),
            );
        }
    }
}

/// Building and rendering from the same starter must produce the same greeting.
query starter {
    package ui-native
    | answer inputs.built == inputs.rendered && contains(
        join_with(inputs.built, "\n"),
        "Hello, world.",
    )
}

/// The starter and Shelf use the same four viewports in different orders.
fn standard_widths(widths: List<Int>) -> Bool {
    sorted(widths) == [320, 390, 768, 1280]
}

examples standard_widths {
    case([320, 390, 768, 1280]) => true;
    case([390, 768, 1280, 320]) => true;
    case([320, 390, 768, 320]) => false;
    case([320, 390, 1280]) => false;
}

/// One keyboard action at each of the four supported widths.
query keyboard {
    package ui-native
    | answer inputs.review.passed == true && inputs.review.totals.exploration.checked == 4
        && inputs.review.totals.exploration.failed == 0
        && standard_widths(pluck(inputs.review.samples, "width"))
        && all(
            inputs.review.samples,
            |sample| sample.exploration.width == sample.width
                && sample.exploration.checked == 1 && sample.exploration.failed == 0,
        )
}

/// A new project must start without a pending or completed job.
query idle {
    package ui-native
    | answer inputs.job.status == "idle" && revision(inputs.job.revision)
}

/// Refusals must leave one durable successful write after restarting the service.
query shelf {
    package ui-native
    | answer inputs.receipt.passed == true && inputs.receipt.restarted == true
        && inputs.receipt.readback == true
        && inputs.receipt.refused == 2
        && inputs.receipt.accepted == 1
        && inputs.receipt.coverage.complete == true
        && inputs.receipt.coverage.verified == 1
        && standard_widths(pluck(inputs.receipt.samples, "width"))
        && all(inputs.receipt.samples, |sample| sample.checked > 0 && sample.failed == 0)
}

/// The same request supplies both runs. Only Replay binds an earlier successful build.
query replay {
    package ui-native
    | answer if inputs.run.passed == true && revision(inputs.run.build) {
        put(verification(), "replay", inputs.run.build)
    } else {
        null
    }
}

/// Keep the entire walk evidence, including order and measurements, on each viewport.
query books {
    package ui-native
    | answer all(
        [inputs.run, inputs.replay],
        |receipt| {
            let sequence = ui-native::Sequence {
                build: receipt.build,
                trace: receipt.trace,
                walkTrace: receipt.walkTrace,
            };
            receipt.format == "entaxis-ui/stateful/1" && receipt.target == "screen"
                && receipt.owner == "ui-books/Books"
                && receipt.colorScheme == "light"
                && receipt.passed == true
                && receipt.pending == 0
                && receipt.failures == []
                && receipt.coverage.complete == true
                && receipt.coverage.failed == 0
                && receipt.coverage.pending == 0
                && receipt.states == 20
                && receipt.keyboard == 72
                && receipt.seed == 104729
                && receipt.walks == 16
                && receipt.walkDepth == 12
                && full_sequence(sequence)
                && pluck(receipt.samples, "width") == [320, 375, 768, 1280]
                && all(
                    receipt.samples,
                    |sample| sample.checked == 72 && sample.failed == 0
                        && sorted(pluck(sample.states, "state")) == range(20)
                        && all(
                            sample.states,
                            |s| s.passed == true && s.visits > 0 && s.tested > 0
                                && measured_reach(default(s.reach, null)),
                        )
                        && len(sample.walks) == 16
                        && all(
                            sample.walks,
                            |w| w.passed == true && w.steps == 12 && w.failed == []
                                && w.tested > 0 && measured_reach(default(w.reach, null)),
                        ),
                )
        },
    )
        && inputs.run.build == inputs.replay.build
        && inputs.run.trace == inputs.replay.trace
        && inputs.run.walkTrace == inputs.replay.walkTrace
        && inputs.run.samples == inputs.replay.samples
}

/// Report the failing Books states without publishing paths or keyboard traces.
query summary {
    package ui-native
    | answer {
        let receipt = inputs.receipt;
        {
            passed: receipt.passed,
            states: receipt.states,
            pending: receipt.pending,
            failures: map(
                receipt.failures,
                |f| {reason: f.reason, component: f.component, line: f.line},
            ),
            samples: map(
                filter(receipt.samples, |sample| sample.failed > 0),
                |sample| {
                    width: sample.width,
                    failed: sample.failed,
                    states: pluck(filter(default(sample.states, []), |s| s.passed == false), "state"),
                },
            ),
        }
    }
}
