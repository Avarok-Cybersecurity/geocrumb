//! Encodes two arbitrary floats and decodes arbitrary bytes: the integer path must agree with
//! the bisection, decoding must accept exactly the alphabet, and a decoded centre must encode
//! back to its geohash up to 20 characters.
#![no_main]

use std::convert::Infallible;

use geocrumb_core::{encode, value_of, Axis, Bisector, Hash, SHORT_CHARS};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (f64, f64, u8, &[u8])| {
    let (latitude, longitude, chars, bytes) = input;

    let mut cell = Bisector::default();
    let bisected: Vec<u8> = (0..SHORT_CHARS)
        .map(|_| {
            let next = cell.next_char(|axis, mid| {
                Ok::<_, Infallible>(if axis == Axis::Longitude { longitude > mid } else { latitude > mid })
            });
            next.unwrap()
        })
        .collect();
    let hash = encode(latitude, longitude, chars.into());
    let shared = hash.len().min(SHORT_CHARS);
    assert_eq!(&hash.as_bytes()[..shared], &bisected[..shared]);
    assert!(Hash::parse(hash.as_bytes()).is_some());

    let valid = bytes.iter().all(|&byte| value_of(byte).is_some());
    let parsed = Hash::parse(bytes);
    assert_eq!(parsed.is_some(), valid);
    if let Some(parsed) = parsed {
        assert_eq!(parsed.texts().is_some(), bytes.len() < 433);
        if bytes.len() <= 20 {
            let cell = parsed.cell();
            assert_eq!(encode(cell.latitude, cell.longitude, bytes.len()).as_bytes(), bytes);
        }
    }
});
