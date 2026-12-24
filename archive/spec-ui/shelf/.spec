spec 0.3

version = 2;

Dependency entaxisUi {
    name: "entaxis-ui";
    digest: "sha256:82b49516ea6d78f36d272c88a922b76d80b1d189e6d14c4330e9601413152590";
}

Project project {
    name: "shelf";
    sources: ["page.spec", "build/kit", "build/screens"];
    deps: [entaxisUi];
}

Build site {
    sources: ["page.spec", "build/kit", "build/screens"];
    deps: [entaxisUi];
    out: "out";
}

Plugin uiWeb {
    name: "ui-web";
    version: "0.1.0";
    protocol: 3;
    contributes: [Contribution.Writer];
    program: "spec-ui";
}

Plugin jsx {
    name: "jsx";
    version: "0.1.0";
    protocol: 4;
    contributes: [Contribution.Reader];
    program: "spec-ui";
}
