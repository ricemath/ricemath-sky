# demand-6ee52dfe52f74b7b90b3c41e165bf23d
Plan: fix remaining gate findings (noqa lint comments, test_slice_inputs_use_the_buffer_protocol failing because ctypes rejects array.array).
Run gate, fix failures, commit.
- fixed parity buffer test to call ctypes layer via _backend_function; running gate next
