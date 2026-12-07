package sky

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

// Given marked examples, when read alongside the document, then code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	document := string(must(os.ReadFile("../docs/go.md")))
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
	document := string(must(os.ReadFile("../docs/go.md")))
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
	if count != 50 {
		t.Fatalf("expected 50 mapped functions, got %d", count)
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
