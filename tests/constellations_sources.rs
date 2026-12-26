//! Repository test: the spec file and PROVENANCE.md say that the constellation rows are made up.
//! It reads `spec/`, which is not in the crate package, so Cargo.toml leaves this file out.

const FIXTURE: &str = include_str!("fixtures/constellations.tsv");

#[test]
fn sources_state_made_up_rows_and_clear_licence() {
    let spec = include_str!("../spec/constellations.yaml");
    let provenance = include_str!("../PROVENANCE.md");
    assert!(spec.contains("MADE UP") && spec.contains("not the IAU boundary table"));
    assert!(provenance.contains("made up") && provenance.contains("not the IAU boundary table"));
    for name in ["Delporte 1930", "Roman 1987"] {
        let at = spec.find(name).expect("cited");
        assert!(
            spec[at..].lines().take(3).any(|l| l.contains("read: none")),
            "{name}"
        );
    }
    for text in [spec, FIXTURE] {
        assert!(!text.contains("GPL") && !text.contains("CeCILL"));
    }
}
