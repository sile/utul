use utul::SPEC;

#[test]
fn spec_is_the_language_written_down() {
    assert!(SPEC.starts_with("# The utul language\n"));
    assert!(SPEC.contains("\n## `rendering`\n"));
}
