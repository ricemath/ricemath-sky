# Install ricemath.com/sky

## Requirements

- Go 1.24 or newer. This is the `go` line of [go.mod](go.mod).
- No C compiler. The package is pure Go.
- No other Go module. The package uses the standard library only.

## Install

Add the latest release to your module:

```sh
go get ricemath.com/sky@latest
```

Add a fixed release. Replace `<version>` with a version, for example `0.1.1`:

```sh
go get ricemath.com/sky@v<version>
```

Import the package in your code:

```go
import "ricemath.com/sky"
```

## Check the install

Save this program as `main.go` in your module and run `go run .`:

```go
package main

import (
	"fmt"

	"ricemath.com/sky"
)

func main() {
	angle, err := sky.MeanObliquity(sky.J2000)
	fmt.Println(angle, err)
}
```

The program prints the mean obliquity of the ecliptic in radians and `<nil>`.

## Direct downloads

If you set `GOPROXY=direct`, use Go 1.25 or newer. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads that name from version 1.25.

## Offline builds

Copy the module into your project with `go mod vendor`. Then build with `go build -mod=vendor ./...`. No network is needed after that.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-sky
cd ricemath-sky/go
go test ./...
```

Some tests read files of the repository outside `go/`. These tests run only in a clone.

## For maintainers

The folder `cgo/` holds the package `skycgo`. It calls the Rust C library. It needs cgo, a C compiler and the build tag `ricemath_capi`. Build the library first with `cargo build --release -p ricemath-sky-capi`. Then run `go test -tags ricemath_capi ./cgo/...` in this folder.

A release is a git tag of the form `go/v<version>`. See [CHANGELOG.md](CHANGELOG.md).
