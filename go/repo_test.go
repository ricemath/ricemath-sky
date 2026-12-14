package sky

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// repoRoot finds the parent folder of the folder that holds go.mod, searching upward from the test folder.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoPath returns the path of rel in the repository. A missing path fails in the repository
// (RICEMATH_REPO_TESTS=1) and skips the test elsewhere.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing in the repository (%v)", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir opens the folder rel of the repository.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

// tablePath gives the path of a replay table. Tables under fixtures/ have a copy in testdata/;
// the others are read from the repository.
func tablePath(t *testing.T, rel string) string {
	t.Helper()
	if strings.HasPrefix(rel, "fixtures/") {
		return "testdata/" + rel
	}
	return repoPath(t, "tests/"+rel)
}
