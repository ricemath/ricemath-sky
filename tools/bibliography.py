"""Source register of the public functions: check it, or write the files made from it.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]

Inputs (see docs/bibliography/README.md): docs/bibliography/works.toml, functions.toml,
first-gaps.txt, docs/missing-citations.txt and docs/methods/*.md. Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys
import tomllib

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
PLAIN_READ = {
    "direct": "read by the author of the entry",
    "via": "not read itself; taken from another work that was read",
    "none": "not read: no one has read this work yet",
}
START, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"
REFS_HEAD = "/// # References"


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.strip().lower()).replace(" ", "-")


def load_list(path: pathlib.Path) -> dict[str, str]:
    """Read a name<TAB>reason file (a name alone is allowed); missing file is empty."""
    out: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                out[name.strip()] = reason.strip()
    return out


class Repo:
    """The register of one checkout."""

    def __init__(self, root: pathlib.Path) -> None:
        """Load the register files below `root`."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = self._toml(bib / "works.toml")
        self.funcs = self._toml(bib / "functions.toml")
        self.gaps = load_list(root / "docs/missing-citations.txt")
        self.first = load_list(bib / "first-gaps.txt")
        self.src = self.scan()

    @staticmethod
    def _toml(path: pathlib.Path) -> dict:
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.exists() else {}

    def scan(self) -> dict[str, tuple[pathlib.Path, int]]:
        """Return the public functions of src/ as name -> (file, line index)."""
        found: dict[str, tuple[pathlib.Path, int]] = {}
        for path in sorted((self.root / "src").glob("*.rs")):
            if path.name == "lib.rs":
                continue
            owner = None
            for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
                if line.startswith("#[cfg(test)]"):
                    break
                head = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
                if line.startswith("impl"):
                    owner = None if " for " in line or not head else head.group(1)
                elif line.startswith("}"):
                    owner = None
                fn = re.match(r"(\s*)pub (?:const )?fn (\w+)", line)
                if fn and (fn.group(1) == "" or owner):
                    found[f"{owner}::{fn.group(2)}" if fn.group(1) else fn.group(2)] = (path, i)
        return found

    def entry(self, name: str) -> tuple[str, dict] | None:
        """Find the entry of a function: its own, or the Type::* entry."""
        if name in self.funcs:
            return name, self.funcs[name]
        if "::" in name and name.split("::", maxsplit=1)[0] + "::*" in self.funcs:
            key = name.split("::", maxsplit=1)[0] + "::*"
            return key, self.funcs[key]
        return None

    def headings(self, ref: str) -> bool:
        """Return True when a method reference docs/methods/<m>.md#<heading> exists."""
        file, _, anchor = ref.partition("#")
        path = self.root / file
        if not file.startswith("docs/methods/") or not path.exists() or not anchor:
            return False
        text = path.read_text(encoding="utf-8")
        return anchor in {slug(h) for h in re.findall(r"^#{1,6}\s+(.*)$", text, re.MULTILINE)}

    def section(self, ref: str) -> str:
        """Return the text of a method section ("" when it is missing)."""
        file, _, anchor = ref.partition("#")
        path = self.root / file
        if not path.exists():
            return ""
        parts = re.split(r"^(#{1,6}\s+.*)$", path.read_text(encoding="utf-8"), flags=re.MULTILINE)
        for i in range(1, len(parts) - 1, 2):
            if slug(parts[i].lstrip("# ")) == anchor:
                return parts[i + 1]
        return ""

    def complete(self, name: str, seen: frozenset[str] = frozenset()) -> bool:
        """Apply the completeness rule of docs/bibliography/README.md."""
        found = self.entry(name)
        if found is None or name in seen:
            return False
        _, ent = found
        kind = ent.get("kind")
        if kind == "same-as":
            return self.complete(ent.get("of", ""), seen | {name})
        text = self.section(ent.get("method", ""))
        if kind == "definition":
            return bool(re.search(r"^Definition:", text, re.MULTILINE))
        if kind == "derived":
            return bool(re.search(r"^Derivation:", text, re.MULTILINE))
        return any(self.ref_counts(ref) for ref in ent.get("refs", []))

    def ref_counts(self, ref: dict) -> bool:
        """Return True when a ref has a locator and was read directly or via a known work."""
        if ref.get("read") not in ("direct", "via") or ref.get("locator", "missing") in (
            "",
            "missing",
        ):
            return False
        return ref["read"] == "direct" or ref.get("via") in self.works

    def check_ref(self, name: str, ref: dict, errors: list[str]) -> None:
        """Append the faults of one ref."""
        work = ref.get("work")
        if work not in self.works:
            errors.append(f"{name}: ref names no work {work!r}; add it to works.toml")
        if ref.get("read") not in READS:
            errors.append(f"{name}: ref {work}: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            errors.append(f"{name}: ref {work}: role must be one of {sorted(ROLES)}")
        if ref.get("read") == "via" and ref.get("via") not in self.works:
            errors.append(f"{name}: ref {work}: read via needs `via` = a key of works.toml")
        if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in (
            "",
            "missing",
        ):
            errors.append(
                f"{name}: ref {work}: a direct or via ref needs a locator; write it from the "
                f"text that was read"
            )

    def check_entry(self, name: str, ent: dict, errors: list[str]) -> None:
        """Append the faults of one entry."""
        kind = ent.get("kind")
        if kind not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if ent.get("refs"):
                errors.append(f"{name}: a same-as entry has no refs")
            if ent.get("of") not in self.funcs:
                errors.append(f"{name}: same-as needs `of` = the key of the plain function entry")
            return
        if not self.headings(ent.get("method", "")):
            errors.append(
                f"{name}: method heading missing; write docs/methods/<module>.md#<heading> "
                f"and the section"
            )
        for ref in ent.get("refs", []):
            self.check_ref(name, ref, errors)

    def spec_faults(self, errors: list[str]) -> None:
        """Check that a spec citation with `work:` claims no more than the register."""
        best: dict[str, int] = {}
        for ent in self.funcs.values():
            for ref in ent.get("refs", []):
                best[ref.get("work", "")] = max(
                    best.get(ref.get("work", ""), 0), RANK.get(ref.get("read"), 0)
                )
        for path in sorted((self.root / "spec").glob("*.yaml")):
            text = path.read_text(encoding="utf-8")
            for block in re.split(r"^\s+- ", text, flags=re.MULTILINE)[1:]:
                work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
                read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
                if not work:
                    continue
                key = work.group(1)
                if key not in self.works:
                    errors.append(f"{path.name}: citation work {key} is not in works.toml")
                elif read and RANK.get(read.group(1), 0) > best.get(key, 0):
                    errors.append(
                        f"{path.name}: citation of {key} says read: {read.group(1)}, the "
                        f"register says less"
                    )

    def source_faults(self, errors: list[str]) -> None:
        """Faults of the public functions: no entry, or not complete and not in the gap list."""
        for name in self.src:
            if self.entry(name) is None and name not in self.gaps:
                errors.append(
                    f"{name}: public function with no entry; add it to functions.toml or to "
                    f"docs/missing-citations.txt"
                )
            elif self.entry(name) and not self.complete(name) and name not in self.gaps:
                errors.append(
                    f"{name}: not complete; add `{name}<TAB>reason` to "
                    f"docs/missing-citations.txt or finish the entry"
                )

    def entry_faults(self, errors: list[str]) -> None:
        """Faults of the entries of functions.toml."""
        for name, ent in self.funcs.items():
            if name.endswith("::*"):
                if not any(n.startswith(name[:-1]) for n in self.src):
                    errors.append(f"{name}: no such type in src/")
            elif name not in self.src:
                errors.append(f"{name}: name does not exist in src/")
            self.check_entry(name, ent, errors)

    def gap_faults(self, errors: list[str]) -> None:
        """Faults of the gap list."""
        for name, reason in self.gaps.items():
            if name not in self.src:
                errors.append(f"{name}: gap name does not exist in src/")
            if name not in self.first:
                errors.append(
                    f"{name}: gap name is not in docs/bibliography/first-gaps.txt (the list "
                    f"only gets shorter)"
                )
            if not reason:
                errors.append(f"{name}: gap line needs a reason after a tab")
            if self.complete(name):
                errors.append(f"{name}: complete, so remove it from docs/missing-citations.txt")

    def check(self) -> list[str]:
        """Return every fault of the register and of the written files."""
        errors: list[str] = []
        self.source_faults(errors)
        self.entry_faults(errors)
        self.gap_faults(errors)
        self.spec_faults(errors)
        for path, text in self.outputs().items():
            have = path.read_text(encoding="utf-8") if path.exists() else None
            if have != text:
                errors.append(
                    f"{path.relative_to(self.root)}: differs from what --write gives; run "
                    f"tools/bibliography.py --write"
                )
        return errors

    # ---- generated text -------------------------------------------------------------

    def cite(self, key: str) -> str:
        """One line that names a work."""
        w = self.works.get(key, {})
        who = "; ".join(w.get("authors", []))
        where = ", ".join(str(w[k]) for k in ("container", "volume", "pages") if k in w)
        doi = f", doi:{w['doi']}" if "doi" in w else ""
        return (
            f"{who} ({w.get('year', '?')}), {w.get('title', '?')}"
            + (f", {where}" if where else "")
            + doi
        )

    def users(self, key: str) -> list[str]:
        """Names of the functions with a ref to a work."""
        return sorted(
            n for n, e in self.funcs.items() if any(r.get("work") == key for r in e.get("refs", []))
        )

    def bib(self) -> str:
        """BibTeX of the works."""
        out = []
        for key in sorted(self.works):
            w = self.works[key]
            typ = {"paper": "article", "book": "book", "report": "techreport"}.get(
                w["kind"], "misc"
            )
            fields = {
                "author": " and ".join(w.get("authors", [])),
                "title": w.get("title"),
                "year": w.get("year"),
                "journal": w.get("container"),
                "volume": w.get("volume"),
                "number": w.get("issue"),
                "pages": w.get("pages"),
                "publisher": w.get("publisher"),
                "doi": w.get("doi"),
                "url": w.get("url"),
            }
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items() if v not in (None, ""))
            out.append(f"@{typ}{{{key},\n{body}\n}}\n")
        return "\n".join(out)

    def page(self) -> str:
        """docs/pages/bibliography.md."""
        intro = (
            "Each work below was named by a function entry. The read state says what was done: "
            "a work that no one read is listed so that the gap stays visible."
        )
        lines = ["# Sources of the functions", "", intro, ""]
        for key in sorted(self.works):
            w = self.works[key]
            reads = {
                r["read"]
                for e in self.funcs.values()
                for r in e.get("refs", [])
                if r.get("work") == key
            }
            state = (
                PLAIN_READ[max(reads, key=lambda r: RANK.get(r, 0))]
                if reads
                else PLAIN_READ["none"]
            )
            lines += [
                f"## {key}",
                "",
                self.cite(key) + ".",
                "",
                f"Publication data checked: {w.get('checked', 'no')}.",
                f"Read state: {state}.",
                "Used by: "
                + (", ".join(f"`{n}`" for n in self.users(key)) or "no function yet")
                + ".",
                "",
            ]
        return "\n".join(lines)

    def refs_text(self, name: str) -> list[str]:
        """Return the # References lines (without the leading ///) of a function."""
        found = self.entry(name)
        assert found
        _key, ent = found
        if ent["kind"] == "same-as":
            return [f"Same as [`{ent['of']}`]: see its references. Status: " + self.status(name)]
        out = [f"Method: `{ent['method']}`. Status: " + self.status(name), ""]
        out.extend(
            f"- {self.cite(r['work'])}; {PLAIN_READ[r['read']]}; "
            f"locator: {r.get('locator', 'missing')}; read: {r['read']}."
            for r in ent.get("refs", [])
        )
        if not ent.get("refs"):
            out.append(f"- This repository ({ent['kind']}).")
        return out

    def status(self, name: str) -> str:
        """complete, or the gap reason."""
        if self.complete(name):
            return "complete."
        reason = re.sub(
            r"\b([a-z][a-z0-9]*(?:_[a-z0-9]+)+)\b", r"`\1`", self.gaps.get(name, "not complete")
        )
        return f"gap: {reason}."

    def counts(self) -> tuple[int, int, int]:
        """Public functions, complete ones, gaps."""
        done = sum(1 for n in self.src if self.complete(n))
        return len(self.src), done, len(self.src) - done

    def readme_line(self) -> str:
        """Return the README line with the true counts."""
        total, done, gap = self.counts()
        return (
            f"Sources: {done} of {total} public functions have a complete source and method entry; "
            f"{gap} are open gaps (see [the "
            f"bibliography](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/bibliography.md))."
        )

    def outputs(self) -> dict[pathlib.Path, str]:
        """Every file that --write makes, as path -> text."""
        r = self.root
        out: dict[pathlib.Path, str] = {
            r / "docs/bibliography/works.bib": self.bib(),
            r / "docs/pages/bibliography.md": self.page(),
        }
        by_file: dict[pathlib.Path, list[str]] = {}
        for name, (path, _) in self.src.items():
            if self.entry(name) and name.split("::")[-1] != "*":
                by_file.setdefault(path, []).append(name)
        for path, names in by_file.items():
            lines = path.read_text(encoding="utf-8").split("\n")
            for name in sorted(names, key=lambda n: -self.src[n][1]):
                lines = self.put_refs(lines, self.src[name][1], self.refs_text(name))
            out[path] = "\n".join(lines)
        fpath = r / "docs/pages/functions.md"
        if fpath.exists():
            out[fpath] = self.functions_page(fpath.read_text(encoding="utf-8"))
        readme = r / "README.md"
        if readme.exists():
            text = readme.read_text(encoding="utf-8")
            block = f"{START}\n{self.readme_line()}\n{END}"
            if START in text:
                text = re.sub(
                    re.escape(START) + r".*?" + re.escape(END),
                    lambda _m: block,
                    text,
                    flags=re.DOTALL,
                )
            else:
                anchor = "\nFor the list of sources, what was read"
                if anchor not in text:
                    msg = "bibliography: README.md has no 'For the list of sources' line"
                    raise SystemExit(msg)
                text = text.replace(anchor, "\n" + block + "\n" + anchor, 1)
            out[readme] = text
        return out

    @staticmethod
    def put_refs(lines: list[str], at: int, text: list[str]) -> list[str]:
        """Replace or add the # References part of the doc block above lines[at]."""
        indent = lines[at][: len(lines[at]) - len(lines[at].lstrip())]
        last = at - 1
        while last >= 0 and not lines[last].lstrip().startswith("///"):
            if lines[last].strip() == "" or lines[last].strip().endswith(("}", ";")):
                return lines
            last -= 1
        first = last
        while first - 1 >= 0 and lines[first - 1].lstrip().startswith("///"):
            first -= 1
        head = indent + REFS_HEAD
        for i in range(first, last + 1):
            if lines[i] == head:
                first_ref = i - 1 if lines[i - 1] == indent + "///" else i
                lines = lines[:first_ref] + lines[last + 1 :]
                last = first_ref - 1
                break
        block = [indent + "///", head, indent + "///"] + [
            (indent + "/// " + t).rstrip() for t in text
        ]
        return lines[: last + 1] + block + lines[last + 1 :]

    def functions_page(self, text: str) -> str:
        """Add or refresh one **Sources:** line below each ### header of a registered function."""
        parts = re.split(r"^(#{2,4} +.*)$", text, flags=re.MULTILINE)
        for i in range(1, len(parts) - 1, 2):
            found = re.match(r"#{2,4} +`?([A-Za-z_][A-Za-z_0-9]*)", parts[i])
            if not found or found.group(1) not in self.src or not self.entry(found.group(1)):
                continue
            name = found.group(1)
            body = re.sub(r"\n\*\*Sources:\*\*[^\n]*\n?", "\n", parts[i + 1]).rstrip("\n")
            found_entry = self.entry(name)
            if found_entry is None:
                continue
            ent = found_entry[1]
            works = ", ".join(sorted({r["work"] for r in ent.get("refs", [])})) or "none"
            method = ent.get("method", ent.get("of", ""))
            line = (
                f"**Sources:** {ent['kind']}; works: {works}; method: `{method}`; "
                f"{self.status(name)}"
            )
            parts[i + 1] = f"{body}\n\n{line}\n\n"
        return "".join(parts)

    def write(self) -> None:
        """Write the generated files."""
        for path, text in self.outputs().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1])
    repo = Repo(root)
    if "--write" in argv:
        repo.write()
        print("bibliography: files written")
        return 0
    if "--list" in argv:
        for name in repo.src:
            print(name)
        return 0
    if "--check" in argv:
        errors = repo.check()
        for e in errors:
            print(f"bibliography: {e}")
        total, done, gap = repo.counts()
        print(
            f"bibliography: {total} public functions, {done} complete, {gap} gaps, "
            f"{len(errors)} faults"
        )
        return 1 if errors else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
