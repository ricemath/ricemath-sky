Plan: rewrite README.md in the new section order, with one section per root function (text from docs/pages/functions.md).
Each README example is a test `readme_sunrise_block_N` in tests/doc_examples.rs. A shadow `println!` captures output; a test compares it with the text block after each example.
Output text comes from running the code, never typed by hand. Update tests/readme_for_users.rs to the new order. Move the citation table to PROVENANCE.md.
- 03:10 read all sources; writing the test blocks first, then README.
