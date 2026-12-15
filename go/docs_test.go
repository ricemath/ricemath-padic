package padic

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoGuide(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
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

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// firstMarkedExample returns the code lines and output lines of the first docs:start part.
func firstMarkedExample(t *testing.T) (code, output []string) {
	t.Helper()
	source := readModuleFile(t, "example_test.go")
	part := strings.Split(source, "// docs:start")[1]
	body, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	code = strings.Split(strings.Trim(body, "\n"), "\n")
	_, out, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("example_test.go: missing Output block")
	}
	out, _, _ = strings.Cut(out, "\n}")
	for _, line := range strings.Split(strings.TrimSpace(out), "\n") {
		output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return code, output
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	if !strings.HasPrefix(readme, "# padic, for Go\n\n**Languages:**") {
		t.Error("README.md: missing title or Languages line")
	}
	if !strings.HasSuffix(readme, "\n<!-- user-page -->\n") {
		t.Error("README.md: the page must end with the user-page line")
	}
	pos := 0
	for _, name := range []string{"Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"} {
		i := strings.Index(readme[pos:], "\n## "+name+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %s missing or out of order", name)
		}
		pos += i + 1
	}
}

func TestReadmeHoldsTheExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	code, output := firstMarkedExample(t)
	_, after, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: missing go block")
	}
	goBlock, after, ok := strings.Cut(after, "\n```")
	if !ok {
		t.Fatal("README.md: unclosed go block")
	}
	_, body, ok := strings.Cut(goBlock, "func main() {\n")
	if !ok {
		t.Fatal("README.md: missing func main")
	}
	body = strings.TrimSuffix(body, "\n}")
	if body != strings.Join(code, "\n") {
		t.Errorf("README.md: go block differs from the first marked example of example_test.go")
	}
	_, text, ok := strings.Cut(after, "```text\n")
	if !ok {
		t.Fatal("README.md: missing text block")
	}
	text, _, _ = strings.Cut(text, "\n```")
	got := strings.Split(text, "\n")
	textAt, _, _ := strings.Cut(readme, "```text\n")
	first := strings.Count(textAt, "\n") + 2
	if len(got) != len(output) {
		t.Fatalf("README.md:%d: output has %d lines, want %d", first, len(got), len(output))
	}
	for i, want := range output {
		if got[i] != want {
			t.Errorf("README.md:%d: got %q, want %q", first+i, got[i], want)
		}
	}
}

func TestDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target, _, _ := strings.Cut(m[1], "#")
			if strings.HasPrefix(target, "https://") || target == "" {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, m[1])
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, m[1], err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := readModuleFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Errorf("CHANGELOG.md: top version %v, want %s", m, Version)
	}
	if !strings.Contains(log, "`go/v") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestNoReplaceText(t *testing.T) {
	bad := []string{"github.com/ricemath/ricemath-padic" + "-rust/go", "replace " + "ricemath.com/padic"}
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
		data, err := fs.ReadFile(root.FS(), path)
		if err != nil {
			return err
		}
		for _, b := range bad {
			if strings.Contains(string(data), b) {
				t.Errorf("%s: contains %q", path, b)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
