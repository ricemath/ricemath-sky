package sky

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// Given marked examples, when read alongside the document, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	pattern := regexp.MustCompile(`(?s)// docs:start\n(.*?)\s*// docs:end\n\s*// Output:\n((?:[\t ]*//[^\n]*\n)+)`)
	matches := pattern.FindAllStringSubmatch(source, -1)
	if len(matches) != 2 {
		t.Fatalf("expected two marked examples, got %d", len(matches))
	}
	var outputs []string
	for _, match := range matches {
		var code []string
		for _, line := range strings.Split(strings.TrimRight(match[1], "\n\t "), "\n") {
			code = append(code, strings.TrimPrefix(line, "\t"))
		}
		if !strings.Contains(document, "```go\n"+strings.Join(code, "\n")+"\n```") {
			t.Errorf("docs/go.md missing Go block starting with %q", code[0])
		}
		for _, line := range strings.Split(strings.TrimSuffix(match[2], "\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	_, after, ok := strings.Cut(document, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("docs/go.md missing expected output marker and text block")
	}
	output, _, ok := strings.Cut(after, "\n```")
	if !ok {
		t.Fatal("docs/go.md missing end of expected output block")
	}
	lines := strings.Split(output, "\n")
	if len(lines) != len(outputs) {
		t.Fatalf("docs/go.md output: got %d lines, want %d", len(lines), len(outputs))
	}
	for i, want := range outputs {
		if lines[i] != want {
			t.Errorf("docs/go.md output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

// Given the Rust-to-Go coverage map, when reading the document, then every function is named.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	file := must(parser.ParseFile(token.NewFileSet(), "sun_events_test.go", nil, 0))
	count := 0
	for _, decl := range file.Decls {
		function, ok := decl.(*ast.FuncDecl)
		if !ok || function.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(function.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			name, ok := entry.Value.(*ast.Ident)
			if !ok {
				return true
			}
			count++
			if !strings.Contains(document, "`"+name.Name+"`") {
				t.Errorf("docs/go.md missing function %s", name.Name)
			}
			return false
		})
	}
	if count != 51 {
		t.Fatalf("expected 51 mapped functions, got %d", count)
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(document, "\n## "+section+"\n") {
			t.Errorf("docs/go.md missing section %s", section)
		}
	}
	if strings.Contains(document, "TODO") {
		t.Error("docs/go.md contains TODO")
	}
}

// markedExample returns the code lines and the output lines of the first marked example.
func markedExample(t *testing.T) (code, output []string) {
	t.Helper()
	source := string(must(os.ReadFile("example_test.go")))
	pattern := regexp.MustCompile(`(?s)// docs:start\n(.*?)\s*// docs:end\n\s*// Output:\n((?:[\t ]*//[^\n]*\n)+)`)
	match := pattern.FindStringSubmatch(source)
	if match == nil {
		t.Fatal("example_test.go has no marked example")
	}
	for _, line := range strings.Split(strings.TrimRight(match[1], "\n\t "), "\n") {
		code = append(code, strings.TrimPrefix(line, "\t"))
	}
	for _, line := range strings.Split(strings.TrimSuffix(match[2], "\n"), "\n") {
		output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return code, output
}

// Given go/README.md, when its headings are read, then the sections of the page are in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	if !strings.HasPrefix(page, "# ") {
		t.Error("README.md does not start with a title")
	}
	last := -1
	for _, name := range []string{"Install", "Quick start", "Functions", "Errors", "Accuracy", "Release notes", "Help"} {
		at := strings.Index(page, "\n## "+name+"\n")
		if at < 0 {
			t.Errorf("README.md missing section %s", name)
			continue
		}
		if at < last {
			t.Errorf("README.md section %s is out of order", name)
		}
		last = at
	}
	for _, want := range []string{
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sky.svg)](https://pkg.go.dev/ricemath.com/sky)",
		"a port of the Rust crate", "go get ricemath.com/sky@latest", "[CHANGELOG.md](CHANGELOG.md)",
		"[LICENSE-MIT](LICENSE-MIT)", "[LICENSE-APACHE](LICENSE-APACHE)", "https://pkg.go.dev/ricemath.com/sky",
	} {
		if !strings.Contains(page, want) {
			t.Errorf("README.md missing %q", want)
		}
	}
}

// Given the first marked example, when README.md is read, then its Go block and output block match.
func TestReadmeHoldsFirstExample(t *testing.T) {
	page := string(must(os.ReadFile("README.md")))
	code, output := markedExample(t)
	body := "func main() {\n"
	for _, line := range code {
		if line == "" {
			body += "\n"
		} else {
			body += "\t" + line + "\n"
		}
	}
	body += "}\n```\n\nIt prints:\n\n```text\n"
	_, after, ok := strings.Cut(page, body)
	if !ok {
		t.Fatalf("README.md has no Go block with the first marked example (starts %q)", code[0])
	}
	block, _, _ := strings.Cut(after, "```")
	lines := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	if len(lines) != len(output) {
		t.Fatalf("README.md output: got %d lines, want %d", len(lines), len(output))
	}
	for i, want := range output {
		if lines[i] != want {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

// documentRoot confines document reads and link checks to the module folder.
func documentRoot(t *testing.T) *os.Root {
	t.Helper()
	root, err := os.OpenRoot(".")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if err := root.Close(); err != nil {
			t.Error(err)
		}
	})
	return root
}

// readDocument reads a file through the confined module root.
func readDocument(t *testing.T, root *os.Root, path string) []byte {
	t.Helper()
	file := must(root.Open(path))
	data, err := io.ReadAll(file)
	if closeErr := file.Close(); closeErr != nil {
		t.Fatal(closeErr)
	}
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// Given the documents of go/, when their links are read, then each is relative to a file or absolute https.
func TestDocumentLinks(t *testing.T) {
	root := documentRoot(t)
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(string(readDocument(t, root, name)), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "../") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if _, err := root.Stat(path); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when it is read, then its top version equals Version and it names the tag form.
func TestChangelogTopVersion(t *testing.T) {
	text := string(must(os.ReadFile("CHANGELOG.md")))
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if top == nil {
		t.Fatal("CHANGELOG.md has no version entry")
	}
	if top[1] != Version {
		t.Errorf("CHANGELOG.md top version %q, want %q", top[1], Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

// Given the files of go/, when they are read, then none names a replace line for this module.
func TestNoReplaceLine(t *testing.T) {
	root := documentRoot(t)
	banned := []string{"replace " + "ricemath.com/sky", "github.com/ricemath/ricemath-sky-" + "rust/go"}
	err := filepath.WalkDir(".", func(path string, entry os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if entry.Name() == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		if strings.HasSuffix(path, "_test.go") || (!strings.HasSuffix(path, ".md") && !strings.HasSuffix(path, ".go")) {
			return nil
		}
		text := string(readDocument(t, root, path))
		for _, word := range banned {
			if strings.Contains(text, word) {
				t.Errorf("%s names %q", path, word)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
