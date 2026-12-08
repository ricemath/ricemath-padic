package padic

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-padic-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("Version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-padic-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestTypedErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "p", Reason: "must be a prime"}
	noValue := &NoValueError{Reason: "division by zero"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input p: must be a prime"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: division by zero"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) {
			t.Fatalf("error contract: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureReader(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	columns := []string{"function", "case", "p", "args", "error", "o", "x"}
	if len(table.Rows) != 4315 || !reflect.DeepEqual(table.Columns, columns) {
		t.Fatal("fixture rows or columns differ")
	}
	for i, column := range columns {
		if table.Col(column) != i {
			t.Fatalf("column %s has wrong index", column)
		}
	}
	if table.Col("absent") != -1 {
		t.Fatal("absent column found")
	}
	for _, data := range []string{"a\tb\nx\n", "a\nx\ty\n", "# no header\n"} {
		path := filepath.Join(t.TempDir(), "invalid.tsv")
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted invalid table %q", data)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing.tsv")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, field := range []string{"0", "1.25", "nan", "inf", "-inf"} {
		v, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("Float(%q): %v", field, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) ||
			(field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) || (field == "0" && v != 0) {
			t.Fatalf("Float(%q) = %v", field, v)
		}
	}
}

func TestFixtureMissingAndLists(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing float must be absent")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("accepted invalid float")
	}
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("Floats: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ";"); err != nil || len(values) != 0 {
		t.Fatal("missing list must be empty")
	}
	for _, field := range []string{"bad", "1;-", ""} {
		if _, err := fixture.Floats(field, ";"); err == nil {
			t.Fatalf("accepted invalid list %q", field)
		}
	}
}
