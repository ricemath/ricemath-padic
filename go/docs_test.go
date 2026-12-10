package padic

import (
	"os"
	"strings"
	"testing"
)

func readGoGuide(t *testing.T) string {
	t.Helper()
	data, err := repoFile(t, "docs/go.md"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoGuide(t)
	data, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(data)
	var outputs []string
	marked := 0
	for _, part := range strings.Split(source, "// docs:start")[1:] {
		code, rest, ok := strings.Cut(part, "// docs:end")
		if !ok {
			t.Fatal("example_test.go: missing docs:end")
		}
		var lines []string
		for _, line := range strings.Split(strings.Trim(code, "\n\t "), "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		block := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(doc, block) {
			t.Errorf("docs/go.md: missing code block for marked example %d", marked+1)
		}
		_, output, ok := strings.Cut(rest, "// Output:\n")
		if !ok {
			t.Fatal("example_test.go: missing Output block")
		}
		output, _, _ = strings.Cut(output, "\n}")
		for _, line := range strings.Split(strings.TrimSpace(output), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
		marked++
	}
	if marked != 2 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", marked)
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(doc, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	actual, _, closed := strings.Cut(after, "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed output block")
	}
	got := strings.Split(actual, "\n")
	if len(got) != len(outputs) {
		t.Fatalf("docs/go.md: output has %d lines, want %d", len(got), len(outputs))
	}
	firstLine := strings.Count(before+marker, "\n") + 1
	for i, want := range outputs {
		if got[i] != want {
			t.Errorf("docs/go.md:%d: got %q, want %q", firstLine+i, got[i], want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoGuide(t)
	for rust := range ports {
		parts := strings.Split(rust, "_")
		for i, part := range parts {
			parts[i] = strings.ToUpper(part[:1]) + part[1:]
		}
		name := strings.Join(parts, "")
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing Go function %s (%s)", name, rust)
		}
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("docs/go.md: missing section %s", section)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("docs/go.md: contains TODO")
	}
}
