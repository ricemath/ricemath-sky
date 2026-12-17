go/sverif_recheck_test.go had no conflict markers after the merge. Go test failed: local_solar_eclipse was still on the Rust-only drop list though it is now bound in Go.
Removed it from the list; go test ./... passes.
