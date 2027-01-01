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

The caller-owned batch interface is provided by Rust, C and Python. Other
language interfaces use their existing scalar calls for these table columns.

| language | function | reason |
| --- | --- | --- |
| ada | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| cobol | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| csharp | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| excel | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| excel-xll | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| fortran | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| go | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| java | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| matlab | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| perl | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| r | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
| wasm | *_batch | Caller-owned double-buffer table interface is scoped to Rust, C and Python; this interface uses the corresponding scalar calls. |
