//! Runnable worked examples of docs/pages/examples.md. Each Rust block is the body of a test here,
//! and the lines it prints must equal the text block that follows it on the page.

use core::cell::RefCell;
use std::path::Path;

thread_local! {
    /// Text that the examples print. Each test compares it with the page through `finish`.
    static SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Capture the printed lines of an example, so a test can compare them with the page.
macro_rules! println {
    ($($arg:tt)*) => {
        SHOWN.with(|shown| {
            let mut shown = shown.borrow_mut();
            shown.push_str(&format!($($arg)*));
            shown.push('\n');
        })
    };
}

/// The text of the page, or None when the folder docs/pages is not in this package.
fn page_text() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        std::println!("worked examples: docs/pages is not in this package; skipped");
        return None;
    }
    let path = root.join("docs/pages/examples.md");
    Some(std::fs::read_to_string(path).expect("docs/pages/examples.md is missing"))
}

/// The Rust blocks of the page, in order (the text between each fence and the next fence).
fn rust_blocks(page: &str) -> Vec<&str> {
    page.split("```rust\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap())
        .collect()
}

/// The text block that follows the Rust block of example `number` (1 is the first example).
fn shown_block(page: &str, number: usize) -> &str {
    page.split("```text\n")
        .nth(number)
        .unwrap_or_else(|| panic!("example {number}: no text block"))
        .split("```")
        .next()
        .unwrap()
}

/// Compare the printed lines of an example with the page. A wrong number fails here.
fn finish(number: usize) {
    let shown = SHOWN.with(|shown| shown.borrow().clone());
    let Some(page) = page_text() else { return };
    assert_eq!(
        shown.trim_end(),
        shown_block(&page, number).trim_end(),
        "example {number}: the printed result differs from the page"
    );
}

/// Given the Rust blocks of the page, when each is compared with its test, then the code is the same.
#[test]
fn worked_examples_blocks_match_tests() {
    let Some(page) = page_text() else { return };
    let tests = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/worked_examples.rs"),
    )
    .expect("tests/worked_examples.rs is missing");
    let blocks = rust_blocks(&page);
    assert_eq!(blocks.len(), 4, "the page has four examples");
    for (index, block) in blocks.iter().enumerate() {
        let number = index + 1;
        let test = tests
            .split_once(&format!("fn worked_examples_block_{number}() {{\n"))
            .unwrap_or_else(|| panic!("example {number}: no test"))
            .1;
        let body = test.split_once("\n}").unwrap().0;
        let code = body
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n");
        let code = code
            .strip_suffix(&format!("finish({number});"))
            .unwrap()
            .trim_end();
        assert_eq!(
            code,
            block.trim_end(),
            "example {number}: the page and the test differ"
        );
    }
}

/// Given a calendar date, when the Julian day is found, then the page shows the day number.
#[test]
fn worked_examples_block_1() {
    use ricemath_sky::julian_day;
    let jd = julian_day(2024, 3, 20.0).unwrap();
    println!("{:.1}", jd);
    finish(1);
}

/// Given a day in TT, when the Sun is found, then the page shows its apparent longitude in degrees.
#[test]
fn worked_examples_block_2() {
    use ricemath_sky::sun_position;
    let sun = sun_position(2_460_500.5).unwrap();
    println!("{:.2}", sun.apparent_longitude.to_degrees());
    finish(2);
}

/// Given two sky points 10 degrees apart in declination, when the angle is found, then it is 10 degrees.
#[test]
fn worked_examples_block_3() {
    use ricemath_sky::angular_separation;
    let gap = angular_separation(0.0, 0.0, 0.0, 10.0_f64.to_radians()).unwrap();
    println!("{:.3}", gap.to_degrees());
    finish(3);
}

/// Given a star at 10 degrees altitude, when the air lift is found, then the page shows it in arcminutes.
#[test]
fn worked_examples_block_4() {
    use ricemath_sky::refraction_from_true;
    let lift = refraction_from_true(10.0_f64.to_radians(), 1013.25, 10.0).unwrap();
    println!("{:.2}", lift.to_degrees() * 60.0);
    finish(4);
}
