package sky

// mustVal returns v and panics when err is not nil: a test call that cannot fail uses it, so no error is dropped.
func mustVal[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
