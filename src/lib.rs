#![doc = include_str!("../README.md")]
// #![no_std]
#![allow(dead_code)]

mod clz;
mod error;
#[cfg(not(target_feature = "sse4.1"))]
mod fallback;
mod parse;
#[cfg(target_arch = "x86_64")]
mod x86_64;

pub use clz::count_leading_zeros;
pub use error::ParseIntError;
use parse::{parse_u64, parse_u128};

mod private {
    pub trait Sealed {}

    macro_rules! impl_sealed {
        ($type:ty) => {
            impl Sealed for $type {}
        };
        ($type:ty, $($rest:tt)*) => {
            impl_sealed!($type);
            impl_sealed!($($rest)*);
        }
    }

    impl_sealed!(
        i8, u8, i16, u16, i32, u32, i64, u64, i128, u128, isize, usize
    );
}

use private::Sealed;

/// Parses primitive integer types from byte slice as non negative,
/// without checking for sign or leading zeros.
pub trait ParsePos: Sized + Sealed {
    /// Parses `bytes` into `Self` with base `B` as a non negative integer,
    /// assuming `bytes` has no leading sign.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseIntError`] when parsing fails. However, this function
    /// does not check for leading signs like '+', so having a sign as the
    /// first byte would be [`ParseIntError::InvalidDigit`]. This function also
    /// doesn't skip leading zeros, so having too many leading zeros could
    /// give [`ParseIntError::TooManyDigits`].
    ///
    /// # Panics
    ///
    /// Panics at compile time (fails to compile) if `B` is outside `2..=36`.
    ///
    /// # Examples
    ///
    /// ```
    /// use parse_num::{ParseIntError, ParsePos};
    ///
    /// assert_eq!(i32::parse_pos::<10>(b"0001234"), Ok(1234));
    /// assert_eq!(u64::parse_pos::<16>(b"ffffffffffffffff"), Ok(0xffffffffffffffff));
    /// assert_eq!(u8::parse_pos::<10>(b"256"), Err(ParseIntError::Overflow));
    /// assert_eq!(i128::parse_pos::<16>(b"000000000000000000000000000000001"), Err(ParseIntError::TooManyDigits { limit: 32 }));
    /// assert_eq!(i16::parse_pos::<2>(b"+1010"), Err(ParseIntError::InvalidDigit { valid_up_to: 0 }));
    /// ```
    fn parse_pos<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError>;
}

/// Parses signed integer types from byte slice as implicitly negative,
/// without checking for sign or leading zeros.
pub trait ParseNeg: Sized + Sealed {
    /// Parses `bytes` into `Self` with base `B` as an implicitly negative
    /// integer, assuming `bytes` has no leading sign.
    ///
    /// # Errors
    ///
    /// Returns a [`ParseIntError`] when parsing fails. However, this function
    /// does not check for leading signs like '+' or '-', so having a sign as
    /// the first byte would be [`ParseIntError::InvalidDigit`]. This function
    /// also doesn't skip leading zeros, so having too many leading zeros could
    /// give [`ParseIntError::TooManyDigits`].
    ///
    /// # Panics
    ///
    /// Panics at compile time (fails to compile) if `B` is outside `2..=36`.
    ///
    /// # Examples
    ///
    /// ```
    /// use parse_num::{ParseIntError, ParseNeg};
    ///
    /// assert_eq!(i32::parse_neg::<10>(b"0001234"), Ok(-1234));
    /// assert_eq!(i64::parse_neg::<16>(b"8000000000000000"), Ok(-9223372036854775808));
    /// assert_eq!(i8::parse_neg::<10>(b"128"), Ok(-128));
    /// assert_eq!(i128::parse_neg::<16>(b"000000000000000000000000000000001"), Err(ParseIntError::TooManyDigits { limit: 32 }));
    /// assert_eq!(i16::parse_neg::<2>(b"-1010"), Err(ParseIntError::InvalidDigit { valid_up_to: 0 }));
    /// ```
    fn parse_neg<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError>;
}

macro_rules! impl_parse_pos {
    ($int:ty) => {
        impl ParsePos for $int {
            fn parse_pos<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError> {
                parse_u64::<B, { <$int>::MAX as u64 }>(bytes).map(|value| value as $int)
            }
        }
    };

    ($int:ty, $($rest:tt)*) => {
        impl_parse_pos!($int);
        impl_parse_pos!($($rest)*);
    };
}

macro_rules! impl_parse_neg {
    ($int:ty) => {
        impl ParseNeg for $int {
            fn parse_neg<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError> {
                parse_u64::<B, { (<$int>::MIN as u64).wrapping_neg() }>(bytes)
                    .map(|value| value.wrapping_neg() as $int)
            }
        }
    };

    ($int:ty, $($rest:tt)*) => {
        impl_parse_neg!($int);
        impl_parse_neg!($($rest)*);
    };
}

impl_parse_pos!(i8, u8, i16, u16, i32, u32, i64, u64, isize, usize);
impl_parse_neg!(i8, i16, i32, i64, isize);

impl ParsePos for i128 {
    fn parse_pos<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError> {
        parse_u128::<B, { i128::MAX as u128 }>(bytes).map(|value| value as i128)
    }
}

impl ParsePos for u128 {
    fn parse_pos<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError> {
        parse_u128::<B, { u128::MAX }>(bytes)
    }
}

impl ParseNeg for i128 {
    fn parse_neg<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError> {
        parse_u128::<B, { (i128::MIN as u128).wrapping_neg() }>(bytes)
            .map(|value| value.wrapping_neg() as i128)
    }
}

/// Parses primitive integer typess from byte slices.
pub trait ParseInt: ParsePos {
    /// Parses `bytes` into `Self` with base `B`, with proper sign handling and
    /// leading zero skipping.
    ///
    /// # Error
    ///
    /// Returns [`ParseIntError`] when parsing fails.
    ///
    /// # Panics
    ///
    /// Panics at compile time (fails to compile) if `B` is outside `2..=36`.
    ///
    /// # Examples
    /// ```
    /// use parse_num::{ParseIntError, ParseInt};
    ///
    /// assert_eq!(i32::parse::<10>(b"0001234"), Ok(1234));
    /// assert_eq!(u64::parse::<16>(b"ffffffffffffffff"), Ok(0xffffffffffffffff));
    /// assert_eq!(i128::parse::<16>(b"000000000000000000000000000000001"), Ok(1));
    /// assert_eq!(i16::parse::<2>(b"+1010"), Ok(0b1010));
    /// assert_eq!(u8::parse::<10>(b""), Err(ParseIntError::Empty));
    /// assert_eq!(u32::parse::<10>(b"02O26"), Err(ParseIntError::InvalidDigit { valid_up_to: 2 }));
    /// ```
    ///
    /// # Notes
    ///
    /// - This function handles signs and skips leading zeros, which adds a small
    /// amount of overhead. Consider using [`ParsePos`] or [`ParseNeg`] for
    /// better control.
    /// - `B` must be known at compile time. If the user wants to parse integers
    /// with a base known at runtime, they may use [`ParseInt::parse_rt`].
    fn parse<const B: u32>(bytes: &[u8]) -> Result<Self, ParseIntError>;

    /// Parses `bytes` into `Self` with base `base`, with proper sign handling and
    /// leading zero skipping.
    ///
    /// # Error
    ///
    /// Returns [`ParseIntError`] when parsing fails.
    ///
    /// # Panics
    ///
    /// Panics if `base` is outside `2..=36`.
    ///
    /// # Examples
    /// ```
    /// use parse_num::{ParseIntError, ParseInt};
    ///
    /// assert_eq!(i32::parse_rt(b"0001234", 10), Ok(1234));
    /// assert_eq!(u64::parse_rt(b"ffffffffffffffff", 16), Ok(0xffffffffffffffff));
    /// assert_eq!(i128::parse_rt(b"000000000000000000000000000000001", 16), Ok(1));
    /// assert_eq!(i16::parse_rt(b"+1010", 2), Ok(0b1010));
    /// assert_eq!(u8::parse_rt(b"", 10), Err(ParseIntError::Empty));
    /// assert_eq!(u32::parse_rt(b"02O26", 10), Err(ParseIntError::InvalidDigit { valid_up_to: 2 }));
    /// ```
    ///
    /// # Notes
    ///
    /// This function dispatches on `base`, which adds slight overhead. If the
    /// base is known at compile time, consider using [`ParseInt::parse`] instead
    /// for better performance.
    fn parse_rt(bytes: &[u8], base: u32) -> Result<Self, ParseIntError> {
        match base {
            2 => Self::parse::<2>(bytes),
            3 => Self::parse::<3>(bytes),
            4 => Self::parse::<4>(bytes),
            5 => Self::parse::<5>(bytes),
            6 => Self::parse::<6>(bytes),
            7 => Self::parse::<7>(bytes),
            8 => Self::parse::<8>(bytes),
            9 => Self::parse::<9>(bytes),
            10 => Self::parse::<10>(bytes),
            11 => Self::parse::<11>(bytes),
            12 => Self::parse::<12>(bytes),
            13 => Self::parse::<13>(bytes),
            14 => Self::parse::<14>(bytes),
            15 => Self::parse::<15>(bytes),
            16 => Self::parse::<16>(bytes),
            17 => Self::parse::<17>(bytes),
            18 => Self::parse::<18>(bytes),
            19 => Self::parse::<19>(bytes),
            20 => Self::parse::<20>(bytes),
            21 => Self::parse::<21>(bytes),
            22 => Self::parse::<22>(bytes),
            23 => Self::parse::<23>(bytes),
            24 => Self::parse::<24>(bytes),
            25 => Self::parse::<25>(bytes),
            26 => Self::parse::<26>(bytes),
            27 => Self::parse::<27>(bytes),
            28 => Self::parse::<28>(bytes),
            29 => Self::parse::<29>(bytes),
            30 => Self::parse::<30>(bytes),
            31 => Self::parse::<31>(bytes),
            32 => Self::parse::<32>(bytes),
            33 => Self::parse::<33>(bytes),
            34 => Self::parse::<34>(bytes),
            35 => Self::parse::<35>(bytes),
            36 => Self::parse::<36>(bytes),
            _ => panic!("base must be in 2..=36"),
        }
    }
}

macro_rules! impl_parse_int {
    (s $int:ty) => {
        impl ParseInt for $int {
            fn parse<const B: u32>(mut bytes: &[u8]) -> Result<Self, ParseIntError> {
                if bytes.is_empty() {
                    return Err(ParseIntError::Empty);
                }

                let first = bytes[0];
                let has_sign = first == b'+' || first == b'-';
                if has_sign {
                    bytes = &bytes[1..];
                    if bytes.is_empty() {
                        return Err(ParseIntError::InvalidDigit { valid_up_to: 0 });
                    }
                }

                let zeros = count_leading_zeros(&bytes[..bytes.len() - 1]);
                bytes = &bytes[zeros..];

                let value = if first != b'-' {
                    <$int>::parse_pos::<B>(bytes)
                } else {
                    <$int>::parse_neg::<B>(bytes)
                };

                match value {
                    Err(ParseIntError::InvalidDigit { valid_up_to }) => Err(ParseIntError::InvalidDigit { valid_up_to: valid_up_to + has_sign as usize + zeros }),
                    rest => rest,
                }
            }
        }
    };
    (u $int:ty) => {
        impl ParseInt for $int {
            fn parse<const B: u32>(mut bytes: &[u8]) -> Result<Self, ParseIntError> {
                use crate::clz::count_leading_zeros;

                if bytes.is_empty() {
                    return Err(ParseIntError::Empty);
                }

                let first = bytes[0];
                let has_sign = first == b'+';
                if has_sign {
                    bytes = &bytes[1..];
                    if bytes.is_empty() {
                        return Err(ParseIntError::InvalidDigit { valid_up_to: 0 });
                    }
                }

                let zeros = count_leading_zeros(&bytes[..bytes.len() - 1]);
                bytes = &bytes[zeros..];

                match <$int>::parse_pos::<B>(bytes) {
                    Err(ParseIntError::InvalidDigit { valid_up_to }) => Err(ParseIntError::InvalidDigit { valid_up_to: valid_up_to + has_sign as usize + zeros }),
                    rest => rest,
                }
            }
        }
    };
    (s $int:ty, $($rest:tt)*) => {
        impl_parse_int!(s $int);
        impl_parse_int!($($rest)*);
    };
    (u $int:ty, $($rest:tt)*) => {
        impl_parse_int!(u $int);
        impl_parse_int!($($rest)*);
    };
}

impl_parse_int!(s i8, u u8, s i16, u u16, s i32, u u32, s i64, u u64, s i128, u u128, s isize, u usize);
