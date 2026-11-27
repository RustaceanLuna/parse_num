//! TODO: test other bases

use core::fmt::Debug;
use core::iter::repeat_n;
use parse_num::{ParseInt, ParseIntError};
use rand::RngExt;
use rand::distr::{Distribution, StandardUniform};
use rand::rngs::StdRng;

const ITERS: usize = 1_000_000;

fn random_input<I>(rng: &mut StdRng) -> (Vec<u8>, Result<I, usize>)
where
    I: ToString,
    StandardUniform: Distribution<I>,
{
    let value = rng.random::<I>();
    let mut bytes = value.to_string().into_bytes();

    if bytes[0] != b'-' {
        if rng.random_bool(0.5) {
            bytes.splice(0..0, repeat_n(b'0', rng.random_range(0..100)));
        }
        if rng.random_bool(0.5) {
            bytes.insert(0, b'+');
        }
    }
    let result = if rng.random_bool(0.2) {
        let index = rng.random_range(0..bytes.len());
        bytes[index] = b'#';
        Err(index)
    } else {
        Ok(value)
    };

    (bytes, result)
}

fn test_type<I>(rng: &mut StdRng)
where
    I: Debug + ToString + PartialEq + ParseInt,
    StandardUniform: Distribution<I>,
{
    for _ in 0..ITERS {
        let (input, result) = random_input(rng);
        match (I::parse::<10>(&input), result) {
            (Ok(ans), Ok(sol)) => assert_eq!(ans, sol),
            (Err(ParseIntError::TooManyDigits { limit: _ }), Err(_)) => (),
            (Err(ParseIntError::InvalidDigit { valid_up_to }), Err(index)) => {
                if valid_up_to != index {
                    println!(
                        "{}{}",
                        String::from_utf8_lossy_owned(input),
                        core::any::type_name::<I>()
                    );
                }
                assert_eq!(valid_up_to, index);
            }
            (ans, sol) => panic!(
                "mismatch: {:?} vs {:?} for integer for input '{}'",
                ans,
                sol,
                String::from_utf8_lossy_owned(input)
            ),
        }
    }
}

#[test]
fn test() {
    let mut rng = rand::make_rng();

    test_type::<i8>(&mut rng);
    test_type::<u8>(&mut rng);
    test_type::<i16>(&mut rng);
    test_type::<u16>(&mut rng);
    test_type::<i32>(&mut rng);
    test_type::<u32>(&mut rng);
    test_type::<i64>(&mut rng);
    test_type::<u64>(&mut rng);
    test_type::<i128>(&mut rng);
    test_type::<u128>(&mut rng);
}
