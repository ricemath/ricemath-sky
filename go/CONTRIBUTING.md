# Contributing to the Go package

## The Go code is a port

The behaviour of the Go code comes from the Rust crate and from the `spec/` folder of this repository. A change of behaviour starts there. Change the Rust crate and the spec first. Then port the change to Go.

## Test

Run the Go tests in this folder:

```sh
go test ./...
```

Run all checks of the repository from its root:

```sh
tools/gate.sh
```

The last line of a good run is `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these tools on `go/`: `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The file [.golangci.yml](.golangci.yml) sets the lint rules. Run the gate before you send a change.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the root of the repository. Do not edit them by hand. The gate checks that the copies are the same.

## Problems

Report problems at https://github.com/ricemath/ricemath-sky/issues.
