//! Check oracle sampling and CLI guards without requiring oracle packages.
use std::process::Command;

#[test]
fn density_preserves_points_and_rejects_fixture_destinations() {
    if std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("SKIP: python3 cannot start");
        return;
    }
    let script = r##"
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
assert grid([]) == []
assert grid([2.0]) == [2.0]
ns["DENSITY"][0] = 10
result = grid(points)
assert result[:3] == points
assert len(result) == len(set(result)) == 30
assert all(0 <= x <= 5 for x in result)
pairs = [(0.0, -2.0), (4.0, 2.0)]
assert len(grid(pairs)) == 20
assert grid(pairs)[:2] == pairs
assert all(0 <= x <= 4 and -2 <= y <= 2 for x, y in grid(pairs))
# Every sampling family must use the shared densification path.
functions = {n.name: n for n in tree.body if isinstance(n, ast.FunctionDef)}
def reaches_grid(name, visited=None):
    visited = set() if visited is None else visited
    if name in visited:
        return False
    visited.add(name)
    if name == "dense_grid":
        return True
    calls = [n.func.id for n in ast.walk(functions[name])
             if isinstance(n, ast.Call) and isinstance(n.func, ast.Name)]
    return any(reaches_grid(call, visited) for call in calls if call in functions)
for name in functions:
    if name.startswith("gen_"):
        assert reaches_grid(name), name
header = functions["header"]
import types
ns.update(sys=types.SimpleNamespace(version_info=(3, 14, 4)),
          mp=types.SimpleNamespace(__version__="1.3.0"),
          np=types.SimpleNamespace(__version__="2.3.5"), VERSION="1.0", ROWS=[])
exec(compile(ast.Module(body=[header], type_ignores=[]), "header", "exec"), ns)
ns["DENSITY"][0] = 1
normal = ns["header"]("2026-12-01")
ns["DENSITY"][0] = 10
dense = ns["header"]("2026-12-01")
assert dense[:-1] == normal
assert dense[-1] == "# density: 10"
assert len([line for line in normal if line.startswith("# route")]) == 2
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
"##;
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
