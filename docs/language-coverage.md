# Which functions each language has

Each language package of ricemath-sky should give you the same functions as the C library. A check in
the gate compares the names in the C header with the files of each language folder. When a function
is not in a language and cannot be there, a row of the table below says why. A function that is only
not written yet is in `tools/language_gaps/LANGUAGE.txt`, one sorted function name per line.
Each language list only gets shorter; a language with no gaps has no file.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
| --- | --- | --- |
| excel | next_apsis_search | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
| excel | planet_transit_search | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
| excel | rise_transit_set | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
| excel-xll | next_apsis_search | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
| excel-xll | planet_transit_search | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
| excel-xll | rise_transit_set | Requires a caller-supplied function; worksheet cells cannot supply callbacks. |
