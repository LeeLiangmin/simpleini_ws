// tests/translated_cases/tests/ts_utf8_conversion_translated.rs
// Translated from legacy test file: tests/ts-utf8-conversion.cpp
// Requires: convert-generic feature (enables SI_UTF8 via SI_CONVERT_GENERIC)

use simpleini_sys::{utf8_decode, utf8_encode, utf8_replacement};

// Source: tests/ts-utf8-conversion.cpp:310-322
// Translated from gtest: Utf8Conversion.BomScalar_EncodesAndDecodes
// Assertion Count: 6
#[test]
fn test_translate_ts_utf8_conversion_utf8conversion_bomscalar_encodesanddecodes() {
    // C++: SI_UTF8::Encode(0xFEFF, buf, 4) -> n=3, buf={EF,BB,BF}
    let encoded = utf8_encode(0xFEFF).expect("encode BOM");
    assert_eq!(encoded[0], 0xEF);
    assert_eq!(encoded[1], 0xBB);
    assert_eq!(encoded[2], 0xBF);

    // C++: SI_UTF8::Decode(src, buf+3, cp) -> true, cp=0xFEFF
    let mut src = &encoded[..3];
    let cp = utf8_decode(&mut src).expect("decode BOM");
    assert_eq!(cp, 0xFEFF);
    assert!(src.is_empty());
}

// Source: tests/ts-utf8-conversion.cpp:324-336
// Translated from gtest: Utf8Conversion.OutOfRangeScalar_EncodesReplacement
// Assertion Count: 6
#[test]
fn test_translate_ts_utf8_conversion_utf8conversion_outofrangescalar_encodesreplacement() {
    // C++: SI_UTF8::Encode(0x110000, buf, 4) -> n=3, buf={EF,BF,BD} (U+FFFD)
    let encoded = utf8_encode(0x110000).expect("encode out-of-range");
    assert_eq!(encoded[0], 0xEF);
    assert_eq!(encoded[1], 0xBF);
    assert_eq!(encoded[2], 0xBD);

    // C++: SI_UTF8::Decode -> cp = REPLACEMENT (U+FFFD)
    let mut src = &encoded[..3];
    let cp = utf8_decode(&mut src).expect("decode replacement");
    assert_eq!(cp, utf8_replacement());
    assert!(src.is_empty());
}

// Source: tests/ts-utf8-conversion.cpp:338-350
// Translated from gtest: Utf8Conversion.SurrogateScalar_EncodesReplacement
// Assertion Count: 6
#[test]
fn test_translate_ts_utf8_conversion_utf8conversion_surrogatescalar_encodesreplacement() {
    // C++: SI_UTF8::Encode(0xD800, buf, 4) -> n=3, buf={EF,BF,BD} (surrogate -> U+FFFD)
    let encoded = utf8_encode(0xD800).expect("encode surrogate");
    assert_eq!(encoded[0], 0xEF);
    assert_eq!(encoded[1], 0xBF);
    assert_eq!(encoded[2], 0xBD);

    // C++: SI_UTF8::Decode -> cp = REPLACEMENT (U+FFFD)
    let mut src = &encoded[..3];
    let cp = utf8_decode(&mut src).expect("decode replacement");
    assert_eq!(cp, utf8_replacement());
    assert!(src.is_empty());
}
