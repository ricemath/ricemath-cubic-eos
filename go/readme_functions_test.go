package cubiceos_test

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

// readmeFunctionBlocks reads go/README.md and returns, for each example marker, the Go block and the text block.
func readmeFunctionBlocks(t *testing.T) (doc string, blocks map[string][2]string) {
	t.Helper()
	data, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	doc = string(data)
	pattern := regexp.MustCompile("(?s)<!-- example: (\\w+) -->\n```go\n(.*?)```\n\n```text\n(.*?)```")
	blocks = map[string][2]string{}
	for _, m := range pattern.FindAllStringSubmatch(doc, -1) {
		blocks[m[1]] = [2]string{m[2], m[3]}
	}
	return doc, blocks
}

// exampleSource returns the marked source of one example, one tab level removed from each line.
func exampleSource(t *testing.T, source, key string) string {
	t.Helper()
	pattern := regexp.MustCompile("(?s)\t+// docs:begin " + key + "\n(.*?)\t+// docs:end\n")
	m := pattern.FindStringSubmatch(source)
	if m == nil {
		t.Fatalf("readme_examples_test.go: no example %s", key)
	}
	return regexp.MustCompile("(?m)^\t{3}").ReplaceAllString(m[1], "")
}

// Given go/README.md, when each function example is run, then its code and its printed output equal the page.
func TestGoReadmeFunctionExamples(t *testing.T) {
	doc, blocks := readmeFunctionBlocks(t)
	source, err := os.ReadFile("readme_examples_test.go")
	if err != nil {
		t.Fatal(err)
	}
	examples := readmeExamples()
	if len(examples) != 50 || len(blocks) != len(examples) {
		t.Fatalf("want 50 examples on the page and in the test, got %d and %d", len(blocks), len(examples))
	}
	for key, run := range examples {
		block, ok := blocks[key]
		if !ok {
			t.Errorf("README.md: no example for %s", key)
			continue
		}
		if want := exampleSource(t, string(source), key); block[0] != want {
			t.Errorf("README.md: %s: code differs from the tested code:\n%s", key, want)
		}
		if got := runReadmeExample(t, run); block[1] != got {
			t.Errorf("README.md: %s: page prints %q, the run prints %q", key, block[1], got)
		}
		if key == "ph_flash" || key == "ps_flash" {
			data, err := os.ReadFile("../docs/go.md")
			if err != nil && !os.IsNotExist(err) {
				t.Fatal(err)
			}
			if err == nil && !strings.Contains(string(data), "```go\n"+block[0]+"```\n\n```text\n"+block[1]+"```") {
				t.Errorf("docs/go.md: %s: example differs from tested example", key)
			}
		}
	}
	if !strings.Contains(doc, "<!-- user-page -->") {
		t.Error("README.md: missing user-page marker")
	}
}

// Given go/README.md, when read, then the set-up block equals the set-up of the tested examples.
func TestGoReadmeSetUpBlock(t *testing.T) {
	doc, _ := readmeFunctionBlocks(t)
	source, err := os.ReadFile("readme_examples_test.go")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile("(?s)func readmeExamples\\(\\) map\\[string\\]func\\(\\) \\{\n(.*?)\treturn merge").FindStringSubmatch(string(source))
	if m == nil {
		t.Fatal("readme_examples_test.go: no set-up")
	}
	setup := regexp.MustCompile("(?m)^\t").ReplaceAllString(m[1], "")
	if !strings.Contains(doc, "```go\n"+setup+"```") {
		t.Error("README.md: the set-up block differs from the tested set-up")
	}
}
