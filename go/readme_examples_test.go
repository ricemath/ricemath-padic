package padic

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// scratchDir is the folder where the page programs run. The tests make it and remove it.
const scratchDir = "zzreadme"

// pageExample is one go block of go/README.md with the text block that follows it.
type pageExample struct {
	code, want string
}

func readmeExamples(t *testing.T) []pageExample {
	t.Helper()
	readme := readModuleFile(t, "README.md")
	re := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")
	matches := re.FindAllStringSubmatch(readme, -1)
	out := make([]pageExample, 0, len(matches))
	for _, m := range matches {
		out = append(out, pageExample{m[1], m[2]})
	}
	return out
}

// runGoSource runs one program inside this module and returns its output.
func runGoSource(t *testing.T, source string) string {
	t.Helper()
	dir := scratchDir
	if err := os.MkdirAll(dir, 0o750); err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := os.RemoveAll(dir); err != nil {
			t.Logf("remove %s: %v", dir, err)
		}
	}()
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+scratchDir).CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimRight(string(out), "\n")
}

func TestReadmeExamplesRunAndMatch(t *testing.T) {
	examples := readmeExamples(t)
	var snippets []pageExample
	complete := 0
	for _, ex := range examples {
		if strings.Contains(ex.code, "package main") {
			complete++
			if got := runGoSource(t, ex.code+"\n"); got != ex.want {
				t.Errorf("README.md: program output\n got: %q\nwant: %q", got, ex.want)
			}
			continue
		}
		snippets = append(snippets, ex)
	}
	if complete < 2 {
		t.Fatalf("README.md: got %d complete programs, want at least 2", complete)
	}
	if len(snippets) < 46 {
		t.Fatalf("README.md: got %d function examples, want at least 46", len(snippets))
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\t\"math/big\"\n\n\tpadic \"ricemath.com/padic\"\n)\n\nvar _ = big.NewInt\n\n")
	for i, ex := range snippets {
		fmt.Fprintf(&src, "func ex%d() {\n%s\n}\n\n", i, ex.code)
	}
	src.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&src, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(runGoSource(t, src.String())+"\n", -1)[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("got %d outputs, want %d", len(parts), len(snippets))
	}
	for i, ex := range snippets {
		if got := strings.TrimRight(parts[i], "\n"); got != ex.want {
			t.Errorf("README.md example %d (%.40q): got %q, want %q", i, ex.code, got, ex.want)
		}
	}
}

func TestReadmeEveryFunctionHasASection(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	for rust := range ports {
		parts := strings.Split(rust, "_")
		for i, part := range parts {
			parts[i] = strings.ToUpper(part[:1]) + part[1:]
		}
		name := strings.Join(parts, "")
		if rust == "new" {
			name = "NewPadic"
		}
		if !strings.Contains(readme, "\n### `"+name+"`\n") && !strings.Contains(readme, "\n### `Padic."+name+"`\n") {
			t.Errorf("README.md: no section for %s (%s)", name, rust)
		}
	}
	for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
		if strings.Count(readme, "- **"+label+":**") < 46 {
			t.Errorf("README.md: fewer than 46 entries of %s", label)
		}
	}
}
