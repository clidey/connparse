package connparse

import (
	"reflect"
	"strings"
	"testing"
)

// Fuzz targets for properties that must hold for every input, not only the
// shared fixtures. `go test` runs each on its seeds. To search for new inputs:
//
//	go test -run '^$' -fuzz FuzzParse -fuzztime 30s
//	go test -run '^$' -fuzz FuzzSafeHidesPassword -fuzztime 30s

// FuzzParse checks that Parse and the functions built on it return for any
// input, give the same result each time, keep the input as raw, and never put
// a credential they parsed into safe.
func FuzzParse(f *testing.F) {
	for _, item := range loadFixtures(f) {
		f.Add(item.Input)
	}
	f.Fuzz(func(t *testing.T, input string) {
		first := Parse(input)
		if second := Parse(input); !reflect.DeepEqual(first, second) {
			t.Fatalf("Parse(%q) gave two different results", input)
		}
		_ = Mask(input, BuiltInDefinitions()...)
		_, _ = Canonicalize(input)
		_ = ParseNormalize(input)
		if !first.OK {
			return
		}
		if first.Value.Raw != input {
			t.Fatalf("raw = %q, want the input %q", first.Value.Raw, input)
		}
		// Which query keys are secret depends on the provider, so only the
		// user info form is checked here, and only when the input has it once:
		// the same text in a path or fragment is not a credential.
		for key, secret := range first.Value.Credentials {
			form := ":" + secret + "@"
			if key != "username" && secret != "" && strings.Count(input, form) == 1 && strings.Contains(first.Value.Safe, form) {
				t.Fatalf("Parse(%q) safe = %q shows credentials.%s", input, first.Value.Safe, key)
			}
		}
	})
}

// plain keeps the letters and digits of value, so the parts of a generated
// URL need no escaping and a password is recognisable wherever it appears.
func plain(value string, limit int) string {
	var kept strings.Builder
	for _, char := range value {
		if kept.Len() == limit {
			break
		}
		if (char >= 'a' && char <= 'z') || (char >= 'A' && char <= 'Z') || (char >= '0' && char <= '9') {
			kept.WriteRune(char)
		}
	}
	return kept.String()
}

// FuzzSafeHidesPassword checks, for every built-in scheme, that the password
// in a URL's user info appears neither in safe nor in Mask's output.
func FuzzSafeHidesPassword(f *testing.F) {
	f.Add("admin", "hunter2hunter2", "db.example.com", "app")
	f.Add("svc", "Zq9xKp4mWv7t", "10.0.0.5", "")
	f.Fuzz(func(t *testing.T, user, password, host, database string) {
		user, password, host, database = "u"+plain(user, 12), plain(password, 24), "h"+plain(host, 12), plain(database, 12)
		if len(password) < 8 {
			t.Skip("too short to tell from other text")
		}
		for _, definition := range BuiltInDefinitions() {
			for _, scheme := range definition.Schemes {
				if strings.Contains(scheme+user+host+database, password) {
					continue
				}
				input := scheme + "://" + user + ":" + password + "@" + host + "/" + database
				if masked := Mask(input, definition); strings.Contains(masked, password) {
					t.Fatalf("Mask(%q) = %q shows the password", input, masked)
				}
				result := Parse(input)
				if result.OK && strings.Contains(result.Value.Safe, password) {
					t.Fatalf("Parse(%q) safe = %q shows the password", input, result.Value.Safe)
				}
			}
		}
	})
}
