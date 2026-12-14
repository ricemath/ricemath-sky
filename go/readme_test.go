package sky

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given each Go block of go/README.md that a text block follows, when the block runs,
// then its printed output equals the text block.
func TestReadmeExamples(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	pattern := regexp.MustCompile("```go\n([^`]*)```\n\n(?:It prints:\n\n)?```text\n([^`]*)```\n")
	matches := pattern.FindAllStringSubmatch(page, -1)
	if len(matches) < 29 {
		t.Fatalf("expected at least 29 examples, got %d", len(matches))
	}
	here := must(filepath.Abs("."))
	for i, match := range matches {
		code, want := match[1], match[2]
		if !strings.HasPrefix(code, "package main") {
			code = "package main\n\nimport (\n\t\"fmt\"\n\n\tsky \"github.com/ricemath/ricemath-sky-rust/go\"\n)\n\nfunc main() {\n" +
				indent(code) + "}\n"
		}
		dir := t.TempDir()
		gomod := "module example\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-sky-rust/go v0.0.0\n\n" +
			"replace github.com/ricemath/ricemath-sky-rust/go => " + here + "\n"
		root, err := os.OpenRoot(dir)
		if err != nil {
			t.Fatal(err)
		}
		for name, text := range map[string]string{"go.mod": gomod, "main.go": code} {
			file, err := root.Create(name)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := file.WriteString(text); err != nil {
				t.Fatal(err)
			}
			if err := file.Close(); err != nil {
				t.Fatal(err)
			}
		}
		if err := root.Close(); err != nil {
			t.Fatal(err)
		}
		cmd := exec.Command("go", "run", ".")
		cmd.Dir = dir
		cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off")
		var out, stderr bytes.Buffer
		cmd.Stdout, cmd.Stderr = &out, &stderr
		if err := cmd.Run(); err != nil {
			t.Errorf("example %d failed: %v\n%s", i+1, err, stderr.String())
			continue
		}
		if out.String() != want {
			t.Errorf("example %d: got %q, want %q", i+1, out.String(), want)
		}
	}
}

func indent(code string) string {
	var b strings.Builder
	for _, line := range strings.Split(strings.TrimRight(code, "\n"), "\n") {
		b.WriteString("\t" + line + "\n")
	}
	return b.String()
}
