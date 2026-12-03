package cubiceos

import (
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(path)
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
	doc := readDocFile(t, "../docs/go.md")
	source := readDocFile(t, "example_test.go")
	for _, problem := range exampleDocProblems(doc, source) {
		t.Error(problem)
	}
}

// Given changed example output, when checked, then the diagnostic names the document line.
func TestDocsGoRejectsChangedOutput(t *testing.T) {
	doc := readDocFile(t, "../docs/go.md")
	source := readDocFile(t, "example_test.go")
	const prefix = "omega_a "
	at := strings.Index(doc, prefix)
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
	doc := readDocFile(t, "../docs/go.md")
	source := readDocFile(t, "flash_test.go")
	_, mapping, ok := strings.Cut(source, "ports := map[string]any{")
	if !ok {
		t.Fatal("missing Rust-to-Go map")
	}
	mapping, _, _ = strings.Cut(mapping, "\n\t}")
	entries := regexp.MustCompile(`"([a-z0-9_]+)":\s*([A-Za-z0-9]+)\[`).FindAllStringSubmatch(mapping, -1)
	if len(entries) != 37 {
		t.Fatalf("want 37 mapped functions, got %d", len(entries))
	}
	for _, entry := range entries {
		for _, name := range entry[1:] {
			if !strings.Contains(doc, "`"+name+"`") {
				t.Errorf("docs/go.md: missing function %s", name)
			}
		}
	}
}
