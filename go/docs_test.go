package cubiceos

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// exampleDocProblems checks marked code and combines the marked examples' outputs in source order.
func exampleDocProblems(doc, source string) []string {
	var problems, outputs []string
	parts := strings.Split(source, "// docs:start\n")
	if len(parts) != 3 {
		return []string{"example_test.go: want two marked examples"}
	}
	for _, part := range parts[1:] {
		code, rest, ok := strings.Cut(part, "// docs:end")
		if !ok {
			return []string{"example_test.go: missing docs:end"}
		}
		lines := strings.Split(strings.TrimSuffix(code, "\t"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		block := "```go\n" + strings.Join(lines, "\n") + "```"
		if !strings.Contains(doc, block) {
			problems = append(problems, "docs/go.md: missing Go block: "+strings.TrimSpace(code))
		}
		_, output, ok := strings.Cut(rest, "// Output:\n")
		if !ok {
			return []string{"example_test.go: missing Output"}
		}
		for _, line := range strings.Split(output, "\n") {
			line = strings.TrimPrefix(line, "\t")
			if !strings.HasPrefix(line, "// ") {
				break
			}
			outputs = append(outputs, strings.TrimPrefix(line, "// "))
		}
	}
	return append(problems, outputDocProblems(doc, outputs)...)
}

func outputDocProblems(doc string, outputs []string) []string {
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		return []string{"docs/go.md: missing expected output block"}
	}
	actual, _, closed := strings.Cut(after, "\n```")
	if !closed {
		return []string{"docs/go.md: unclosed expected output block"}
	}
	lines := strings.Split(actual, "\n")
	if len(lines) != len(outputs) {
		return []string{fmt.Sprintf("docs/go.md: output has %d lines, want %d", len(lines), len(outputs))}
	}
	var problems []string
	first := strings.Count(before+marker, "\n") + 1
	for i, want := range outputs {
		if lines[i] != want {
			problems = append(problems, fmt.Sprintf("docs/go.md:%d: got %q, want %q", first+i, lines[i], want))
		}
	}
	return problems
}

// Given the document and examples, when compared, then marked code and output agree.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	for _, problem := range exampleDocProblems(doc, source) {
		t.Error(problem)
	}
}

// Given changed example output, when checked, then the diagnostic names the document line.
func TestDocsGoRejectsChangedOutput(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	const prefix = "omega_a "
	start := strings.Index(doc, "<!-- expected output of go/example_test.go -->")
	if start < 0 {
		t.Fatal("missing expected output marker")
	}
	at := strings.Index(doc[start:], prefix)
	if at >= 0 {
		at += start
	}
	if at < 0 {
		t.Fatal("missing OmegaA output")
	}
	changed := doc[:at] + strings.Replace(doc[at:], prefix, "changed ", 1)
	problems := exampleDocProblems(changed, source)
	want := fmt.Sprintf("docs/go.md:%d:", strings.Count(doc[:at], "\n")+1)
	if len(problems) != 1 || !strings.HasPrefix(problems[0], want) {
		t.Fatalf("want one diagnostic at %s, got %v", want, problems)
	}
}

// Given the Rust-to-Go coverage map, when read, then each mapped function appears in the document.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "flash_test.go")
	_, mapping, ok := strings.Cut(source, "ports := map[string]any{")
	if !ok {
		t.Fatal("missing Rust-to-Go map")
	}
	mapping, _, _ = strings.Cut(mapping, "\n\t}")
	entries := regexp.MustCompile(`"([a-z0-9_]+)":\s*([A-Za-z0-9]+)\[`).FindAllStringSubmatch(mapping, -1)
	if len(entries) != 39 {
		t.Fatalf("want 39 mapped functions, got %d", len(entries))
	}
	for _, entry := range entries {
		for _, name := range entry[1:] {
			if !strings.Contains(doc, "`"+name+"`") {
				t.Errorf("docs/go.md: missing function %s", name)
			}
		}
	}
}

// Given the user document, when read, then required usage and accuracy guidance is present.
func TestDocsGoRequiredGuidance(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	for _, text := range []string{
		"## Status\n", "## Use\n", "## API\n", "## Errors\n", "## Results and bits\n", "## Tests\n", "## Example\n",
		"Go 1.24 or newer", "standard library", "go get ricemath.com/cubic-eos@latest", "fixture row's tolerance",
		"same bounds as the Rust tests", "not bit-identical", "`T(x*y) + z`", "FMA",
	} {
		if !strings.Contains(strings.Join(strings.Fields(doc), " "), strings.Join(strings.Fields(text), " ")) {
			t.Errorf("docs/go.md: missing %q", text)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md contains TODO")
	}
}

// firstExampleDoc returns the first marked example code and the output lines of go/example_test.go.
func firstExampleDoc(t *testing.T) (doc string, want []string) {
	t.Helper()
	source := readDocFile(t, "example_test.go")
	_, part, ok := strings.Cut(source, "// docs:start\n")
	if !ok {
		t.Fatal("example_test.go: missing docs:start")
	}
	code, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	lines := strings.Split(strings.TrimSuffix(code, "\t"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	_, output, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("example_test.go: missing Output")
	}
	var outputs []string
	for _, line := range strings.Split(output, "\n") {
		line = strings.TrimPrefix(line, "\t")
		if !strings.HasPrefix(line, "// ") {
			break
		}
		outputs = append(outputs, strings.TrimPrefix(line, "// "))
	}
	return strings.Join(lines, "\n"), outputs
}

// Given go/README.md, when read, then its sections are in the required order.
func TestGoReadmeSectionsInOrder(t *testing.T) {
	doc := readDocFile(t, "README.md")
	at := 0
	for _, heading := range []string{
		"# cubiceos, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n",
		"## Release notes\n", "## Help\n", "## Technical notes\n", "<!-- user-page -->",
	} {
		i := strings.Index(doc[at:], heading)
		if i < 0 {
			t.Fatalf("README.md: missing or out of order: %q", heading)
		}
		at += i + len(heading)
	}
}

// Given go/README.md and the first example, when compared, then code and output agree and a diff names the line.
func TestGoReadmeHoldsFirstExample(t *testing.T) {
	doc := readDocFile(t, "README.md")
	code, outputs := firstExampleDoc(t)
	_, goBlock, ok := strings.Cut(doc, "```go\n")
	if !ok {
		t.Fatal("README.md: missing go block")
	}
	goBlock, _, _ = strings.Cut(goBlock, "```")
	flat := make([]string, 0, 16)
	for _, line := range strings.Split(goBlock, "\n") {
		flat = append(flat, strings.TrimPrefix(line, "\t"))
	}
	if !strings.Contains(strings.Join(flat, "\n"), strings.TrimSpace(code)) {
		t.Errorf("README.md: go block does not hold the first marked example:\n%s", code)
	}
	for _, line := range []string{"package main", "func main() {"} {
		if !strings.Contains(goBlock, line) {
			t.Errorf("README.md: go block missing %q", line)
		}
	}
	before, textBlock, ok := strings.Cut(doc, "```text\n")
	if !ok {
		t.Fatal("README.md: missing text block")
	}
	textBlock, _, _ = strings.Cut(textBlock, "```")
	lines := strings.Split(strings.TrimSuffix(textBlock, "\n"), "\n")
	first := strings.Count(before, "\n") + 2
	if len(lines) != len(outputs) {
		t.Fatalf("README.md:%d: output has %d lines, want %d", first, len(lines), len(outputs))
	}
	for i, want := range outputs {
		if lines[i] != want {
			t.Errorf("README.md:%d: got %q, want %q", first+i, lines[i], want)
		}
	}
}

// Given the module documents, when their links are read, then each is relative to a file in go/ or https.
func TestGoDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		prose := regexp.MustCompile("(?s)```.*?```").ReplaceAllString(readDocFile(t, name), "")
		for _, m := range link.FindAllStringSubmatch(prose, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") {
				t.Errorf("%s: link %q is neither relative nor https", name, target)
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if file == "" {
				continue
			}
			if _, err := os.Stat(filepath.Clean(file)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version equals Version.
func TestGoChangelogTopVersion(t *testing.T) {
	doc := readDocFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(doc)
	if m == nil {
		t.Fatal("CHANGELOG.md: no version entry")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(doc, "go/v<version>") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

// Given the files in go/, when read, then none uses a replace line for this module.
func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	module := "ricemath.com/" + "cubic-eos"
	oldPath := "github.com/ricemath/ricemath-cubic-eos" + "-rust/go"
	root, err := os.OpenRoot(".")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cerr := root.Close(); cerr != nil {
			t.Error(cerr)
		}
	}()
	err = fs.WalkDir(root.FS(), ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		data, readErr := fs.ReadFile(root.FS(), path)
		if readErr != nil {
			return readErr
		}
		text := string(data)
		if strings.Contains(text, oldPath) {
			t.Errorf("%s: names %s", path, oldPath)
		}
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, module) &&
				(strings.HasPrefix(strings.TrimSpace(line), "replace") || strings.Contains(line, "=>")) {
				t.Errorf("%s: replace line for %s: %q", path, module, line)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

// TestDocsUncertaintyComesAfterPlainCalls checks that the uncertainty section is last and states that plain calls do not change.
func TestDocsUncertaintyComesAfterPlainCalls(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	i := strings.Index(doc, "\n## Uncertainty\n")
	if i < 0 || i < strings.Index(doc, "\n## API\n") || i < strings.Index(doc, "\n## Alpha functions") {
		t.Fatal("docs/go.md: uncertainty section missing or not after the plain sections")
	}
	section := doc[i:]
	for _, want := range []string{"Plain calls do not change", "WilsonK(&c", "WilsonKU("} {
		if !strings.Contains(section, want) {
			t.Errorf("uncertainty section lacks %q", want)
		}
	}
	if strings.Contains(doc[:i], "WilsonKU") || strings.Contains(doc[:i], "Measured") {
		t.Error("plain sections discuss uncertainty")
	}
}
