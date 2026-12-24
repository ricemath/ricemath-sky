package sky

import (
	"math"
	"strings"
	"testing"
)

// Given docs/go.md, when reading it in order, then the plain example comes first with no
// mention of uncertainty and the later section shows plain and U calls and says plain calls do not change.
func TestDocsGoIntroducesPlainCallsBeforeUncertainty(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	section := strings.Index(document, "\n## Uncertainty\n")
	example := strings.Index(document, "\n## Example\n")
	if section < 0 || example < 0 || example > section {
		t.Fatalf("section order: example %d, uncertainty %d", example, section)
	}
	if strings.Contains(strings.ToLower(document[:section]), "uncertain") {
		t.Error("docs/go.md mentions uncertainty before its uncertainty section")
	}
	later := document[section:]
	for _, want := range []string{"sky.RefractionFromApparent(", "sky.RefractionFromApparentU(", "Plain calls do not change"} {
		if !strings.Contains(later, want) {
			t.Errorf("uncertainty section missing %q", want)
		}
	}
}

// Given the documented calls, when they run offline, then the U call takes one Measured per input
// in plain order and its nominal result has the same bits as the plain result.
func TestDocsGoUncertainCallMatchesPlain(t *testing.T) {
	plain, err := RefractionFromApparent(0.5, 1010, 10)
	if err != nil {
		t.Fatal(err)
	}
	u, err := RefractionFromApparentU(Measured{Value: 0.5, StdDev: 0.001}, Exact(1010), Measured{Value: 10, StdDev: 1})
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(u.Value) != math.Float64bits(plain) {
		t.Errorf("nominal %v differs from plain %v", u.Value, plain)
	}
	if !(u.StdDev > 0) {
		t.Errorf("std dev %v", u.StdDev)
	}
	document := string(repoFile(t, "docs/go.md"))
	for _, line := range []string{
		fmtG("refraction %.10g rad", plain),
		fmtG("nominal %.10g rad", u.Value),
		fmtG("std dev %.4g rad", u.StdDev),
	} {
		if !strings.Contains(document, line) {
			t.Errorf("docs/go.md missing output line %q", line)
		}
	}
}
