// Package fixture reads the shared tab-separated reference tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds the column names and unparsed data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with inconsistent field counts.
func Read(path string) (result *Table, err error) {
	file, err := os.Open(filepath.Clean(path))
	if err != nil {
		return nil, fmt.Errorf("open fixture: %w", err)
	}
	defer func() {
		if closeErr := file.Close(); closeErr != nil && err == nil {
			result, err = nil, fmt.Errorf("close fixture: %w", closeErr)
		}
	}()
	table := &Table{}
	scanner := bufio.NewScanner(file)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the index of a named column, or -1 if absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, true, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		v, ok, err := Float(item)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("missing number in fixture list")
		}
		values[i] = v
	}
	return values, nil
}
