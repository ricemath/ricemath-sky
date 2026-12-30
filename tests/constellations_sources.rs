//! Repository test: the spec file and PROVENANCE.md say that the constellation rows are made up.
//! It reads `spec/`, which is not in the crate package, so Cargo.toml leaves this file out.

/// The text of a joined file: `tools/parts.py --show` joins the parts at run time.
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    String::from_utf8(out.stdout).expect("utf-8")
}

const FIXTURE: &str = include_str!("fixtures/constellations.tsv");

#[test]
fn sources_state_made_up_rows_and_clear_licence() {
    let spec = include_str!("../spec/constellations.yaml");
    let provenance = joined("PROVENANCE.md");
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
