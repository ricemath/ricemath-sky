//! Check oracle sampling and CLI guards without requiring oracle packages.
use std::process::Command;

#[test]
fn density_preserves_points_and_rejects_fixture_destinations() {
    let script = r#"
import argparse
import ast
import pathlib
from itertools import pairwise
source = pathlib.Path("tools/oracle/gen_fixtures.py").read_text()
tree = ast.parse(source)
names = {"dense_grid", "parse_args"}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(nodes) == 2, "density helpers must exist"
ns = dict(argparse=argparse, pathlib=pathlib, FIX=pathlib.Path("tests/fixtures").resolve(), DENSITY=[1], pairwise=pairwise)
exec(compile(ast.Module(body=nodes, type_ignores=[]), "density_helpers", "exec"), ns)
grid = ns["dense_grid"]
points = [0.0, 2.0, 5.0]
assert grid(points) == points
ns["DENSITY"][0] = 10
result = grid(points)
assert result[:3] == points
assert len(result) == len(set(result)) == 30
assert all(0 <= x <= 5 for x in result)
pairs = [(0.0, -2.0), (4.0, 2.0)]
assert len(grid(pairs)) == 20
assert grid(pairs)[:2] == pairs
parse = ns["parse_args"]
for options in (["--density", "0"], ["--density", "-1"], ["--density", "1.5"],
                ["--density", "10"], ["--density", "10", "--out", "tests/fixtures"],
                ["--density", "10", "--out", "tests/fixtures/child"]):
    try:
        parse(["--date", "2026-12-01", *options])
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError(options)
args = parse(["--date", "2026-12-01", "--density", "10", "--out", "target/dense"])
assert args.density == 10
assert args.out == pathlib.Path("target/dense")
assert parse(["--date", "2026-12-01"]).density == 1
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("python3 is required by the repository gate");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
