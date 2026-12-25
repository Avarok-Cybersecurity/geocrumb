//! The integer path against the binary64 bisection it replaces, over adversarial inputs.

use core::convert::Infallible;

use geocrumb_core::{encode, encode_short, value_of, Axis, Bisector, Hash, ALPHABET, SHORT_CHARS};
use proptest::prelude::*;

fn bisected(latitude: f64, longitude: f64, chars: usize) -> String {
    let mut cell = Bisector::default();
    (0..chars)
        .map(|_| {
            let byte: Result<u8, Infallible> = cell.next_char(|axis, mid| {
                Ok(if axis == Axis::Longitude {
                    longitude > mid
                } else {
                    latitude > mid
                })
            });
            char::from(byte.unwrap())
        })
        .collect()
}

/// Every kind of coordinate: ordinary, any bit pattern, and on or one ulp beside a cell edge.
fn coordinate(limit: f64) -> impl Strategy<Value = f64> {
    let edge = (0u32..=34, any::<u64>(), -1i64..=1).prop_map(move |(bits, index, ulps)| {
        let edge = (index & ((1 << bits) - 1)) as f64 * 2.0 * limit / (1u64 << bits) as f64 - limit;
        f64::from_bits(edge.to_bits().wrapping_add_signed(ulps))
    });
    prop_oneof![
        -1.2 * limit..1.2 * limit,
        any::<u64>().prop_map(f64::from_bits),
        edge
    ]
}

fn geohash(chars: std::ops::RangeInclusive<usize>) -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(prop::sample::select(&ALPHABET[..]), chars)
}

proptest! {
    #[test]
    fn short_encoding_equals_bisection(lat in coordinate(90.0), lon in coordinate(180.0)) {
        let short = encode_short(lat, lon);
        prop_assert_eq!(std::str::from_utf8(&short).unwrap(), bisected(lat, lon, SHORT_CHARS));
    }

    #[test]
    fn a_shorter_geohash_is_a_prefix(lat in coordinate(90.0), lon in coordinate(180.0), n in 0usize..40) {
        let long = encode(lat, lon, 40);
        prop_assert_eq!(encode(lat, lon, n), &long[..n]);
    }

    /// A 12-character hash is decoded by the integer path; its cell must be the one bisection
    /// reaches, and its text the exact centre rounded by the standard library.
    #[test]
    fn short_decoding_equals_the_direct_arithmetic(hash in geohash(0..=12)) {
        let parsed = Hash::parse(&hash).unwrap();
        let cell = parsed.cell();
        let (mut lat, mut lon) = ((-90.0f64, 90.0f64), (-180.0f64, 180.0f64));
        let bits = hash.iter().flat_map(|&b| {
            let value = value_of(b).unwrap();
            (0..5).rev().map(move |shift| (value >> shift) & 1 == 1)
        });
        for (i, upper) in bits.enumerate() {
            let axis = if i % 2 == 0 { &mut lon } else { &mut lat };
            let mid = (axis.0 + axis.1) / 2.0;
            *(if upper { &mut axis.0 } else { &mut axis.1 }) = mid;
        }
        prop_assert_eq!(cell.latitude, (lat.0 + lat.1) / 2.0);
        prop_assert_eq!(cell.longitude, (lon.0 + lon.1) / 2.0);
        prop_assert_eq!(cell.latitude_error, (lat.1 - lat.0) / 2.0);
        prop_assert_eq!(cell.longitude_error, (lon.1 - lon.0) / 2.0);

        let [lat_text, lon_text] = parsed.texts().unwrap();
        for (text, centre, error) in [
            (lat_text, cell.latitude, cell.latitude_error),
            (lon_text, cell.longitude, cell.longitude_error),
        ] {
            let decimals = ((-error.log10()).round().max(1.0) - 1.0) as usize;
            let full = format!("{centre:.decimals$}");
            let expected = if decimals > 0 { full.trim_end_matches('0') } else { &full };
            prop_assert_eq!(text.as_str(), expected);
        }
    }

    #[test]
    fn centres_encode_back_to_their_geohash(hash in geohash(0..=20)) {
        let cell = Hash::parse(&hash).unwrap().cell();
        let again = encode(cell.latitude, cell.longitude, hash.len());
        prop_assert_eq!(again.as_bytes(), &hash[..]);
    }

    #[test]
    fn any_bytes_parse_or_are_rejected(bytes in proptest::collection::vec(any::<u8>(), 0..500)) {
        let valid = bytes.iter().all(|&b| value_of(b).is_some());
        let parsed = Hash::parse(&bytes);
        prop_assert_eq!(parsed.is_some(), valid);
        if let Some(hash) = parsed {
            prop_assert_eq!(hash.texts().is_some(), bytes.len() < 433);
        }
    }

    #[test]
    fn values_and_bytes_agree(hash in geohash(0..=440)) {
        let parsed = Hash::parse(&hash).unwrap();
        let valued = Hash::from_values(hash.iter().map(|&b| value_of(b).unwrap()).collect());
        prop_assert_eq!(parsed.cell(), valued.cell());
    }
}

#[test]
fn spec_examples() {
    assert_eq!(encode(42.6, -5.6, 12), "ezs42e44yx96");
    assert_eq!(encode(42.6, -5.6, 30), "ezs42e44yx9675pdcpwdmguxbpbpbp");
    assert_eq!(encode(0.0, 0.0, 12), "7zzzzzzzzzzz");
    assert_eq!(encode(f64::NAN, 0.0, 12), "5bpbpbpbpbpb");
    assert_eq!(encode(f64::INFINITY, f64::NEG_INFINITY, 12), "bpbpbpbpbpbp");
    let text = |hash: &str| {
        let [lat, lon] = Hash::parse(hash.as_bytes()).unwrap().texts().unwrap();
        (lat.as_str().to_owned(), lon.as_str().to_owned())
    };
    let pair = |lat: &str, lon: &str| (lat.to_owned(), lon.to_owned());
    assert_eq!(text(""), pair("0", "0"));
    assert_eq!(text("e"), pair("22", "-22"));
    assert_eq!(text("7zzz"), pair("-0", "-0"));
    assert_eq!(text("zzzzzzzzzzzz"), pair("90.", "180."));
    assert_eq!(
        text(&"s".repeat(30)),
        pair("26.12903225806451956714", "29.0322580645161281154")
    );
}
