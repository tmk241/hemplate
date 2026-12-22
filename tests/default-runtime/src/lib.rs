use hemplate::Hemplate;

// The default facade continues to provide the derive without Cargo feature changes.
#[derive(Hemplate)]
pub struct Greeting {
    title: String,
    name: String,
    items: Vec<String>,
    nested: NestedContent,
}

#[derive(Hemplate)]
pub struct NestedContent {
    text: String,
}

#[test]
fn default_facade_matches_runtime_only_output() -> Result<(), hemplate::RenderError> {
    let html = Greeting {
        title: "Wasm Runtime".into(),
        name: "<script>alert('xss')</script>".into(),
        items: vec!["one".into(), "<b>two</b>".into()],
        nested: NestedContent {
            text: "<em>nested</em>".into(),
        },
    }
    .render()?;

    // This exact oracle is shared by the runtime-only facade test.
    assert_eq!(
        html,
        "<!DOCTYPE html><html><head><title>Wasm Runtime</title></head><body><h1>Wasm Runtime</h1><p class=\"greeting\">Hello, &lt;script&gt;alert(&#x27;xss&#x27;)&lt;/script&gt;!</p><section><strong>&lt;em&gt;nested&lt;/em&gt;</strong></section><ul><li>one</li><li>&lt;b&gt;two&lt;/b&gt;</li></ul></body></html>"
    );
    Ok(())
}

/// The derive parses templates while the application compiles; what the
/// application itself links holds no parser.
#[test]
fn an_application_links_no_parser_with_the_default_features()
-> Result<(), Box<dyn std::error::Error>> {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "tree",
            "--manifest-path",
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
        ])
        .args(["--edges", "normal,no-proc-macro"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let graph = String::from_utf8(output.stdout)?;
    assert!(graph.contains("hemplate-runtime"), "{graph}");
    for forbidden in ["hemplate-parser", "hemplate-core", "tree-sitter"] {
        assert!(!graph.contains(forbidden), "{forbidden} in:\n{graph}");
    }
    Ok(())
}
