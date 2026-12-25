//! The examples of docs/guide/numbers-with-an-uncertainty.md print what the page shows.

use ricemath_sky::time::{delta_t, delta_t_u};
use ricemath_sky::uncertain::Measured;

/// Return the text of the first block of the page that follows the given heading line.
fn block_after<'a>(page: &'a str, heading: &str) -> &'a str {
    let rest = page.split_once(heading).expect("heading").1;
    let rest = rest.split_once("```text\n").expect("text block").1;
    rest.split_once("```").expect("end of block").0
}

/// Given the plain Rust example, when it runs, then it prints the line on the page.
#[test]
fn guide_plain_example_prints_shown_line() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let shown = block_after(page, "<!-- output: plain -->");
    let got = format!("{}\n", delta_t(2000.0).unwrap());
    assert_eq!(shown, got);
}

/// Given the uncertain Rust example, when it runs, then it prints the lines on the page.
#[test]
fn guide_uncertain_example_prints_shown_lines() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let shown = block_after(page, "<!-- output: uncertain -->");
    let year = Measured::new(2000.0, 0.1).unwrap();
    let result = delta_t_u(year).unwrap();
    let got = format!("{}\n{}\n", result.value, result.std_dev);
    assert_eq!(shown, got);
    assert_eq!(result.value.to_bits(), delta_t(2000.0).unwrap().to_bits());
}

/// Given a year within 2 standard deviations of the limit, when called, then the warning names the input.
#[test]
fn guide_warning_example_prints_shown_line() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let shown = block_after(page, "<!-- output: warning -->");
    let year = Measured::new(9999.0, 1.0).unwrap();
    let result = delta_t_u(year).unwrap();
    let got = format!("{}\n", result.warning.unwrap());
    assert_eq!(shown, got);
}

/// Given a negative `std_dev`, when `Measured::new` runs, then the error names `std_dev`.
#[test]
fn guide_bad_std_dev_error_names_std_dev() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    let shown = block_after(page, "<!-- output: bad std_dev -->");
    let err = Measured::new(2000.0, -0.1).unwrap_err();
    let got = format!("{err}\n");
    assert_eq!(shown, got);
}

/// Given the guide and the README, when read, then each shows the plain call before any uncertain call.
#[test]
fn pages_put_plain_call_first_and_say_nothing_changes() {
    let page = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
    assert!(page.contains("## Without uncertainty nothing changes"));
    let plain = page.find("delta_t(2000.0)").unwrap();
    let uncertain = page.find("delta_t_u(").unwrap();
    assert!(plain < uncertain);
    let index = include_str!("../docs/guide/index.md");
    assert!(index.contains("numbers-with-an-uncertainty.md"));
    let readme = include_str!("../README.md");
    let section = readme.find("\n## Numbers with an uncertainty").unwrap();
    assert!(!readme[..section].to_lowercase().contains("uncertain"));
    assert!(readme[section..].contains("docs/guide/numbers-with-an-uncertainty.md"));
    let funcs = include_str!("../docs/pages/functions.md");
    assert!(funcs.contains("numbers-with-an-uncertainty.md"));
}
