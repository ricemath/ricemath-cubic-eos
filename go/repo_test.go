package cubiceos

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"

	"ricemath.com/cubic-eos/internal/fixture"
)

// repoPath returns the absolute path of rel, a path from the repository root
// (the parent folder of go/). It finds go.mod upward from the working folder.
// A missing path is a fault when RICEMATH_REPO_TESTS is 1, else a skip.
func repoPath(t *testing.T, rel string) string {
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
			t.Fatalf("go.mod not found above the working folder")
		}
		dir = parent
	}
	path := filepath.Join(filepath.Dir(dir), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing", path)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// dataTable reads a table of tests/data in the repository.
func dataTable(t *testing.T, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read(repoPath(t, "tests/data/"+name))
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
