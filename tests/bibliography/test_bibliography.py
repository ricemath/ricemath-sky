"""Tests of tools/bibliography.py on a small sample repository (standard library only).

Run: python3 -I tests/bibliography/test_bibliography.py
Each test builds a sample in a temporary folder, runs the check and looks for the fault it names.
"""

from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

TOOL = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
spec = importlib.util.spec_from_file_location("bibliography", TOOL)
if spec is None or spec.loader is None:
    msg = "cannot load tools/bibliography.py"
    raise SystemExit(msg)
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = (
    "/// Doc.\npub fn alpha(x: f64) -> f64 {\n    x\n}\n\n"
    "/// Doc.\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
)
WORKS = (
    '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\n'
    'title = "T"\nyear = 2000\nchecked = "no"\n'
)
METHODS = "# Methods\n\n## alpha\n\nDefinition: alpha is x.\n\n## beta\n\nSteps of the code.\n"
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith2000", locator = "p. 3", read = "direct", role = "formula" }]\n'
)


class Sample:
    """A sample repository with a few files that a test can change."""

    def __init__(self, **over: str) -> None:
        """Write the sample files; `over` replaces or adds files."""
        self.dir = tempfile.TemporaryDirectory()
        root = pathlib.Path(self.dir.name)
        files = {
            "src/m.rs": SRC,
            "src/lib.rs": "",
            "docs/bibliography/works.toml": WORKS,
            "docs/bibliography/functions.toml": FUNCS,
            "docs/bibliography/first-gaps.txt": "",
            "docs/missing-citations.txt": "",
            "docs/methods/m.md": METHODS,
            "spec/m.yaml": (
                'citations:\n  - source: "x"\n    work: smith2000\n'
                '    locator: "p. 3"\n    read: direct\n'
            ),
        }
        files.update(over)
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        self.root = root

    def faults(self, *, write: bool = True) -> list[str]:
        """Write the generated files (so that they match) and return the faults."""
        if write:
            bib.Repo(self.root).write()
        return bib.Repo(self.root).check()

    def close(self) -> None:
        """Test: close."""
        self.dir.cleanup()


class BibliographyTests(unittest.TestCase):
    """Each failure of the check, proved on a small sample."""

    def run_sample(self, expect: str | None, **over: str) -> None:
        """Test: run sample."""
        sample = Sample(**over)
        self.addCleanup(sample.close)
        faults = sample.faults()
        if expect is None:
            assert not faults
        else:
            assert any(expect in f for f in faults), f"{expect!r} not in {faults}"

    def test_clean_sample_passes(self) -> None:
        """Test: clean sample passes."""
        self.run_sample(None)

    def test_function_with_no_entry_fails_and_is_named(self) -> None:
        """Test: function with no entry fails and is named."""
        self.run_sample(
            "beta: public function with no entry",
            **{"docs/bibliography/functions.toml": FUNCS.split('["beta"]', maxsplit=1)[0]},
        )

    def test_gap_list_accepts_a_function_without_entry(self) -> None:
        """Test: gap list accepts a function without entry."""
        funcs = FUNCS.split('["beta"]', maxsplit=1)[0]
        self.run_sample(
            None,
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "beta\tnext part\n",
                "docs/bibliography/first-gaps.txt": "beta\n",
                "spec/m.yaml": 'citations:\n  - source: "x"\n    work: smith2000\n    read: none\n',
            },
        )

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        """Test: incomplete function must be in gap list."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.run_sample("beta: not complete", **{"docs/bibliography/functions.toml": funcs})

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Test: gap name not in first gaps fails."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.run_sample(
            "beta: gap name is not in",
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "beta\tnot read\n",
            },
        )

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Test: complete function in gap list fails."""
        self.run_sample(
            "alpha: complete, so remove",
            **{
                "docs/missing-citations.txt": "alpha\tx\n",
                "docs/bibliography/first-gaps.txt": "alpha\n",
            },
        )

    def test_name_not_in_src_fails(self) -> None:
        """Test: name not in src fails."""
        self.run_sample(
            "gamma: name does not exist in src/",
            **{
                "docs/bibliography/functions.toml": FUNCS
                + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'
            },
        )

    def test_ref_with_unknown_work_fails(self) -> None:
        """Test: ref with unknown work fails."""
        self.run_sample(
            "names no work",
            **{
                "docs/bibliography/functions.toml": FUNCS.replace(
                    'work = "smith2000"', 'work = "nobody1999"'
                )
            },
        )

    def test_missing_via_fails(self) -> None:
        """Test: missing via fails."""
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        self.run_sample("needs `via`", **{"docs/bibliography/functions.toml": funcs})

    def test_missing_heading_fails(self) -> None:
        """Test: missing heading fails."""
        self.run_sample(
            "beta: method heading missing",
            **{"docs/methods/m.md": "# Methods\n\n## alpha\n\nDefinition: x.\n"},
        )

    def test_direct_ref_without_locator_fails(self) -> None:
        """Test: direct ref without locator fails."""
        self.run_sample(
            "needs a locator",
            **{"docs/bibliography/functions.toml": FUNCS.replace('"p. 3"', '"missing"')},
        )

    def test_written_file_that_differs_fails(self) -> None:
        """Test: a doc comment that differs from what --write gives fails."""
        sample = Sample()
        self.addCleanup(sample.close)
        sample.faults()
        path = sample.root / "src/m.rs"
        text = path.read_text(encoding="utf-8").replace("# References", "# Changed")
        path.write_text(text, encoding="utf-8")
        assert any("m.rs: differs" in f for f in sample.faults(write=False))

    def test_made_files_are_written_and_not_compared(self) -> None:
        """Test: --check writes works.bib and does not compare it."""
        sample = Sample()
        self.addCleanup(sample.close)
        sample.faults()
        bibfile = sample.root / "docs/bibliography/works.bib"
        bibfile.write_text("changed\n", encoding="utf-8")
        assert not any("works.bib" in f for f in sample.faults(write=False))
        assert bibfile.read_text(encoding="utf-8") != "changed\n"

    def test_spec_citation_may_not_claim_more_than_the_register(self) -> None:
        """Test: spec citation may not claim more than the register."""
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        sample = Sample(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "beta\tx\n",
                "docs/bibliography/first-gaps.txt": "beta\n",
            }
        )
        self.addCleanup(sample.close)
        assert any("says read: direct, the register says less" in f for f in sample.faults())

    def test_same_as_follows_the_plain_function(self) -> None:
        """Test: same as follows the plain function."""
        src = SRC + "\n/// Doc.\npub fn alpha_u(x: f64) -> f64 {\n    x\n}\n"
        funcs = FUNCS + '\n["alpha_u"]\nkind = "same-as"\nof = "alpha"\n'
        self.run_sample(None, **{"src/m.rs": src, "docs/bibliography/functions.toml": funcs})


if __name__ == "__main__":
    unittest.main()
