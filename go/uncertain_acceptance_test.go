package cubiceos

import (
	"strings"
	"testing"
)

// Given the reference table, when both replay loaders read it, then every data row is replayed by one of them.
func TestUncertainReferenceEveryRowIsReplayed(t *testing.T) {
	lines := strings.Split(strings.TrimSpace(string(repoFile(t, "tests/data/uncertain_reference.tsv"))), "\n")
	want := len(lines) - 2
	got := len(refRows(t)) + len(rootRows(t))
	if got != want {
		t.Fatalf("replay loaders cover %d rows, table has %d", got, want)
	}
}

// Given docs/go.md, when the sections are read in order, then the first plain example has no uncertainty
// text and a later uncertainty section shows the plain and U calls and says plain calls do not change.
func TestGoDocPlainCallComesBeforeUncertainty(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	head, section, ok := strings.Cut(doc, "\n## Uncertainty\n")
	if !ok {
		t.Fatal("docs/go.md has no Uncertainty section")
	}
	if strings.Contains(strings.ToLower(head), "uncertain") || strings.Contains(head, "StdDev") {
		t.Fatal("uncertainty is discussed before its section")
	}
	if !strings.Contains(head, "```go") {
		t.Fatal("no plain example before the uncertainty section")
	}
	for _, s := range []string{"Plain calls do not change", "cubiceos.WilsonK(", "cubiceos.WilsonKU("} {
		if !strings.Contains(section, s) {
			t.Fatalf("uncertainty section lacks %q", s)
		}
	}
	if strings.Index(section, "WilsonK(") > strings.Index(section, "WilsonKU(") {
		t.Fatal("plain call must come first in the side by side example")
	}
}
