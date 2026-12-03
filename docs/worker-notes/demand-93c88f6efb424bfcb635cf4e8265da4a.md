Review finding: gate exited 2 because perl -c of FFI.pm and Sky.pm needs FFI::Platypus at compile time.
Fix: load FFI::Platypus, ::Record, ::Memory, ::Buffer lazily (require at first use). Gate is now GATE GREEN.
Not run here: prove (FFI::Platypus missing), perlcritic, perltidy (not installed).
