//go:build cgo && ricemath_capi

package skycgo

import (
	"os"
	"path/filepath"
	"testing"
)

// repoFile reads the file rel of the repository: the parent folder of the folder with go.mod.
// A missing file fails when RICEMATH_REPO_TESTS=1 and skips the test otherwise.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("go.mod not found above the test folder")
		}
		dir = parent
	}
	data, err := os.ReadFile(filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel)))
	if err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing in the repository (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return data
}
