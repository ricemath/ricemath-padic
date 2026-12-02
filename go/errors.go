package padic

import "errors"

// ErrInvalidInput identifies an input that fails validation.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies a result that does not exist or cannot be represented.
var ErrNoValue = errors.New("no value")

// InvalidInputError identifies the argument and why it is invalid.
type InvalidInputError struct {
	Name, Reason string
}

func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}

// NoValueError explains why valid inputs produce no representable result.
type NoValueError struct {
	Reason string
}

func (e *NoValueError) Error() string {
	return "no value: " + e.Reason
}

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool {
	return target == ErrNoValue
}
