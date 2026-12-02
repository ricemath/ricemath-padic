// Package fixture reads the shared exact reference tables.
package fixture

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds the column names and rows of a tab-separated fixture.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (*Table, error) {
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture %s: empty header", path)
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s line %d: got %d fields, want %d", path, i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing header", path)
	}
	return table, nil
}

// Col returns the column index, or -1 if name is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a numeric field, including nan and infinities; '-' is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated numeric list; '-' is an empty list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, 0, len(parts))
	for _, part := range parts {
		v, ok, err := Float(part)
		if err != nil {
			return nil, fmt.Errorf("fixture list: %w", err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list: missing element")
		}
		values = append(values, v)
	}
	return values, nil
}
