# Source register of the public functions

Every public function shows where its method comes from and how it works inside. The statement must be
true, so a gap stays visible until it is closed. `tools/bibliography.py` checks the register and makes
the files that the website reads (`python3 -I tools/bibliography.py --check` or `--write`).

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` is where the
  publication data were checked and the date, or "no". It does not say that anyone read the work.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`;
  `refs` = list of `{work, locator, read, via, role}`; `note`. `read` is `direct`, `via` (then `via` is the
  key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
  `kind` is published, textbook, derived, definition, algorithm, constants or same-as (a bulk, `_u`,
  `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source. The heading is the anchor of `method`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` (this folder): the names at the start; it only gets shorter.

## When a function is complete

- `definition`: its section has a line that starts with `Definition:`; `derived`: its section has a line
  that starts with `Derivation:` and the derivation from stated starting equations.
- Another kind: at least one ref with a locator (not `missing`) and `read` direct, or via with a known `via`.
- `same-as`: the plain function is complete. Fitted coefficients cannot be derived.

A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list.
Never write a page, equation or locator that was not read. A spec citation of a publication gets
`work: <key>` and its `read` may not say more than the register.

## Generated files (do not edit by hand)

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of each registered
function, one `**Sources:**` line for each function of `docs/pages/functions.md`, and the counts line of
`README.md` between the `bibliography` markers.
