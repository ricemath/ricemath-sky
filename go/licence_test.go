package sky

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the file at the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceFiles {
		t.Run(name, func(t *testing.T) {
			want := repoFile(t, name)
			got, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(got, want) {
				t.Fatalf("%s: differs from the file at the repository root", name)
			}
		})
	}
}
