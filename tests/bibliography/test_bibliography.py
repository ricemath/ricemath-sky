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
    raise SystemExit("cannot load tools/bibliography.py")
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

SRC = "/// Doc.\npub fn alpha(x: f64) -> f64 {\n    x\n}\n\n/// Doc.\npub fn beta(x: f64) -> f64 {\n    x\n}\n"
WORKS = '[smith2000]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
METHODS = "# Methods\n\n## alpha\n\nDefinition: alpha is x.\n\n## beta\n\nSteps of the code.\n"
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/m.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "smith2000", locator = "p. 3", read = "direct", role = "formula" }]\n'
)


class Sample:
    """A sample repository with a few files that a test can change."""

    def __init__(self, **over: str) -> None:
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
            "spec/m.yaml": "citations:\n  - source: \"x\"\n    work: smith2000\n    locator: \"p. 3\"\n    read: direct\n",
        }
        files.update(over)
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        self.root = root

    def faults(self, write: bool = True) -> list[str]:
        """Write the generated files (so that they match) and return the faults."""
        if write:
            bib.Repo(self.root).write()
        return bib.Repo(self.root).check()

    def close(self) -> None:
        self.dir.cleanup()


class BibliographyTests(unittest.TestCase):
    def run_sample(self, expect: str | None, **over: str) -> None:
        sample = Sample(**over)
        self.addCleanup(sample.close)
        faults = sample.faults()
        if expect is None:
            self.assertEqual(faults, [])
        else:
            self.assertTrue(any(expect in f for f in faults), f"{expect!r} not in {faults}")

    def test_clean_sample_passes(self) -> None:
        self.run_sample(None)

    def test_function_with_no_entry_fails_and_is_named(self) -> None:
        self.run_sample("beta: public function with no entry", **{"docs/bibliography/functions.toml": FUNCS.split('["beta"]')[0]})

    def test_gap_list_accepts_a_function_without_entry(self) -> None:
        funcs = FUNCS.split('["beta"]')[0]
        self.run_sample(None, **{"docs/bibliography/functions.toml": funcs,
                                 "docs/missing-citations.txt": "beta\tnext part\n",
                                 "docs/bibliography/first-gaps.txt": "beta\n",
                                 "spec/m.yaml": "citations:\n  - source: \"x\"\n    work: smith2000\n    read: none\n"})

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.run_sample("beta: not complete", **{"docs/bibliography/functions.toml": funcs})

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.run_sample("beta: gap name is not in", **{"docs/bibliography/functions.toml": funcs,
                                                       "docs/missing-citations.txt": "beta\tnot read\n"})

    def test_complete_function_in_gap_list_fails(self) -> None:
        self.run_sample("alpha: complete, so remove", **{"docs/missing-citations.txt": "alpha\tx\n",
                                                         "docs/bibliography/first-gaps.txt": "alpha\n"})

    def test_name_not_in_src_fails(self) -> None:
        self.run_sample("gamma: name does not exist in src/", **{"docs/bibliography/functions.toml": FUNCS + '\n["gamma"]\nkind = "same-as"\nof = "alpha"\n'})

    def test_ref_with_unknown_work_fails(self) -> None:
        self.run_sample("names no work", **{"docs/bibliography/functions.toml": FUNCS.replace('work = "smith2000"', 'work = "nobody1999"')})

    def test_missing_via_fails(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        self.run_sample("needs `via`", **{"docs/bibliography/functions.toml": funcs})

    def test_missing_heading_fails(self) -> None:
        self.run_sample("beta: method heading missing", **{"docs/methods/m.md": "# Methods\n\n## alpha\n\nDefinition: x.\n"})

    def test_direct_ref_without_locator_fails(self) -> None:
        self.run_sample("needs a locator", **{"docs/bibliography/functions.toml": FUNCS.replace('"p. 3"', '"missing"')})

    def test_written_file_that_differs_fails(self) -> None:
        sample = Sample()
        self.addCleanup(sample.close)
        sample.faults()
        (sample.root / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
        self.assertTrue(any("works.bib: differs" in f for f in sample.faults(write=False)))

    def test_spec_citation_may_not_claim_more_than_the_register(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        sample = Sample(**{"docs/bibliography/functions.toml": funcs, "docs/missing-citations.txt": "beta\tx\n",
                           "docs/bibliography/first-gaps.txt": "beta\n"})
        self.addCleanup(sample.close)
        self.assertTrue(any("says read: direct, the register says less" in f for f in sample.faults()))

    def test_same_as_follows_the_plain_function(self) -> None:
        src = SRC + "\n/// Doc.\npub fn alpha_u(x: f64) -> f64 {\n    x\n}\n"
        funcs = FUNCS + '\n["alpha_u"]\nkind = "same-as"\nof = "alpha"\n'
        self.run_sample(None, **{"src/m.rs": src, "docs/bibliography/functions.toml": funcs})


if __name__ == "__main__":
    unittest.main()
