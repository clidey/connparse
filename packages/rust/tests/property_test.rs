//! Properties that must hold for every input, checked on generated inputs.
//! A small fixed-seed generator stands in for a fuzzing library: the crate
//! keeps no test dependencies and every run checks the same inputs.

use connparse::{built_in_definitions, canonicalize, mask, parse, parse_normalize};
use serde_json::Value;

struct Generator(u64);

impl Generator {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }

    fn word(&mut self, alphabet: &[char], min: usize, max: usize) -> String {
        let length = min + self.below(max - min + 1);
        (0..length)
            .map(|_| alphabet[self.below(alphabet.len())])
            .collect()
    }
}

fn letters_and_digits() -> Vec<char> {
    ('a'..='z').chain('A'..='Z').chain('0'..='9').collect()
}

/// For every built-in scheme, the password in a URL's user info appears
/// neither in `safe` nor in `mask`'s output.
#[test]
fn password_never_shows_in_safe_or_mask() {
    let alphabet = letters_and_digits();
    let mut generator = Generator(0x9E37_79B9_7F4A_7C15);
    for definition in built_in_definitions() {
        for scheme in &definition.schemes {
            for _ in 0..20 {
                let user = format!("u{}", generator.word(&alphabet, 0, 8));
                let host = format!("h{}", generator.word(&alphabet, 0, 8));
                let database = generator.word(&alphabet, 0, 8);
                let password = generator.word(&alphabet, 8, 24);
                if format!("{scheme}{user}{host}{database}").contains(&password) {
                    continue;
                }
                let input = format!("{scheme}://{user}:{password}@{host}/{database}");
                let masked = mask(&input, Some(&definition));
                assert!(
                    !masked.contains(&password),
                    "mask({input:?}) = {masked:?} shows the password"
                );
                let result = parse(&input, None);
                if let Some(address) = result.value.filter(|_| result.ok) {
                    assert!(
                        !address.safe.contains(&password),
                        "parse({input:?}) safe = {:?} shows the password",
                        address.safe
                    );
                }
            }
        }
    }
}

/// A percent sign followed by one ASCII character and then a multi-byte
/// character is not an escape, and decoding it must not split the character.
#[test]
fn percent_before_a_multi_byte_character_does_not_panic() {
    for input in [
        "postgres://user:%aé@db.example.com/app",
        "postgres://user@db.example.com/%aé",
        "postgres://user@db.example.com/app?name=%1é",
    ] {
        let _ = parse(input, None);
        let _ = mask(input, None);
        let _ = canonicalize(input, None);
        let _ = parse_normalize(input, None);
    }
}

/// Damaged versions of the shared fixtures never make the parser panic, and
/// the same input always gives the same result.
#[test]
fn damaged_fixtures_parse_the_same_way_twice() {
    let text = std::fs::read_to_string("../../specs/fixtures/compatibility.json").unwrap();
    let fixtures: Vec<Value> = serde_json::from_str(&text).unwrap();
    let mut alphabet = letters_and_digits();
    alphabet.extend(":/@?#&=%;,.[]-_ \0é".chars());
    let mut generator = Generator(0x2545_F491_4F6C_DD1D);
    for fixture in &fixtures {
        let original: Vec<char> = fixture["input"].as_str().unwrap().chars().collect();
        for _ in 0..10 {
            let mut damaged = original.clone();
            for _ in 0..=generator.below(3) {
                let at = generator.below(damaged.len() + 1);
                match generator.below(3) {
                    0 if at < damaged.len() => {
                        damaged.remove(at);
                    }
                    1 if at < damaged.len() => {
                        damaged[at] = alphabet[generator.below(alphabet.len())];
                    }
                    _ => damaged.insert(at, alphabet[generator.below(alphabet.len())]),
                }
            }
            let input: String = damaged.into_iter().collect();
            let first = serde_json::to_string(&parse(&input, None)).unwrap();
            let second = serde_json::to_string(&parse(&input, None)).unwrap();
            assert_eq!(first, second, "parse({input:?}) gave two different results");
            let _ = mask(&input, None);
            let _ = canonicalize(&input, None);
            let _ = parse_normalize(&input, None);
        }
    }
}
