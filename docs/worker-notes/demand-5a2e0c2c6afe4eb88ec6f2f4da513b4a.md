I will inspect the existing batch implementation and benchmark page before changing them.
I will preserve scalar bit behavior, caller-owned buffers, and no_std support.
I will reproduce the reported Python lint issue and use focused checks rather than the full gate.

Existing implementation passes focused ruff and refurb; the reported structured-report errors do not reproduce as code findings. I am checking the function budget and focused batch tests.
