use crate::ParseIntError;
#[cfg(not(target_feature = "sse4.1"))]
use crate::fallback::*;
#[cfg(target_feature = "sse4.1")]
use crate::x86_64::*;

const BYTE2DIGIT: [u8; 256] = {
    let mut table = [255; 256];

    let mut i = 0;
    while i < 10 {
        table[(i + b'0') as usize] = i;
        i += 1;
    }

    i = 0;
    while i < 26 {
        table[(i + b'A') as usize] = i + 10;
        table[(i + b'a') as usize] = i + 10;
        i += 1;
    }

    table
};

pub fn scalar_u64<const B: u32, const MAX: u64>(bytes: &[u8]) -> Result<u64, ParseIntError> {
    let mut acc = 0u64;
    let mut overflow = false;
    let mut o1;
    let mut o2;
    for i in 0..bytes.len() {
        let digit = BYTE2DIGIT[bytes[i] as usize];
        if digit >= B as u8 {
            return Err(ParseIntError::InvalidDigit { valid_up_to: i });
        }
        (acc, o1) = acc.overflowing_mul(B as u64);
        (acc, o2) = acc.overflowing_add(digit as u64);
        overflow |= o1 | o2;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}

pub fn scalar_u128<const B: u32, const MAX: u128>(bytes: &[u8]) -> Result<u128, ParseIntError> {
    let mut acc = 0u128;
    let mut overflow = false;
    let mut o1;
    let mut o2;
    for i in 0..bytes.len() {
        let digit = BYTE2DIGIT[bytes[i] as usize];
        if digit >= B as u8 {
            return Err(ParseIntError::InvalidDigit { valid_up_to: i });
        }
        (acc, o1) = acc.overflowing_mul(B as u128);
        (acc, o2) = acc.overflowing_add(digit as u128);
        overflow |= o1 | o2;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}

#[cfg(not(target_feature = "sse4.1"))]
pub fn parse_u64<const B: u32, const MAX: u64>(bytes: &[u8]) -> Result<u64, ParseIntError> {
    const {
        assert!(B >= 2 && B <= 36, "base must be in 2..=36");
    }
    let limit = MAX.ilog(B as u64) as usize + 1;
    let len = bytes.len();

    if len == 0 {
        return Err(ParseIntError::Empty);
    }
    if len > limit {
        return Err(ParseIntError::TooManyDigits { limit });
    }

    if B > 10 || len <= 4 {
        return scalar_u64::<B, MAX>(bytes);
    }

    let rem = (len - 1) % 8 + 1;
    let mut acc = {
        let mut chunk = unsafe { load_partial(&bytes[..rem]) };
        let index = normalize::<B>(&mut chunk);
        if index < rem {
            return Err(ParseIntError::InvalidDigit { valid_up_to: index });
        }
        chunk <<= (8 - rem) << 3;
        accumulate::<B>(&mut chunk)
    };
    let mut overflow = false;
    let mut o1;
    let mut o2;
    let mut i = rem;
    while i < len {
        let mut chunk = unsafe { bytes.as_ptr().add(i).cast::<u64>().read_unaligned() };
        let index = normalize::<B>(&mut chunk);
        if index < 8 {
            return Err(ParseIntError::InvalidDigit {
                valid_up_to: i + index,
            });
        }
        let a = accumulate::<B>(&mut chunk);
        (acc, o1) = acc.overflowing_mul((B as u64).pow(8));
        (acc, o2) = acc.overflowing_add(a);
        overflow |= o1 | o2;

        i += 8;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}

#[inline(always)]
#[cfg(target_feature = "sse4.1")]
pub fn parse_u64<const B: u32, const MAX: u64>(bytes: &[u8]) -> Result<u64, ParseIntError> {
    const {
        assert!(B >= 2 && B <= 36, "base must be in 2..=36");
    }
    let limit = MAX.ilog(B as u64) as usize + 1;
    let len = bytes.len();

    if len == 0 {
        return Err(ParseIntError::Empty);
    }
    if len > limit {
        return Err(ParseIntError::TooManyDigits { limit });
    }

    if len <= 4 {
        return scalar_u64::<B, MAX>(bytes);
    }

    if B > 16 {
        debug_assert!(limit <= BYTES);
        let mut chunk = unsafe { load_partial(bytes) };
        let index = normalize::<B>(&mut chunk);
        if index < len {
            return Err(ParseIntError::InvalidDigit { valid_up_to: index });
        }
        shift_left_bytes(&mut chunk, 16 - len as u32);
        return accumulate_u128::<B>(&mut chunk)
            .try_into()
            .map_err(|_| ParseIntError::Overflow);
    }

    let rem = (len - 1) % BYTES + 1;
    let mut acc = {
        let mut chunk = unsafe { load_partial(&bytes[..rem]) };
        let index = normalize::<B>(&mut chunk);
        if index < rem {
            return Err(ParseIntError::InvalidDigit { valid_up_to: index });
        }
        shift_left_bytes(&mut chunk, (BYTES - rem) as u32);
        accumulate_u64::<B>(&mut chunk)
    };
    let mut overflow = false;
    let mut o1;
    let mut o2;
    let mut i = rem;
    while i < len {
        let mut chunk = unsafe { load_unaligned(bytes.as_ptr().add(i)) };
        let index = normalize::<B>(&mut chunk);
        if index < BYTES {
            return Err(ParseIntError::InvalidDigit {
                valid_up_to: i + index,
            });
        }
        let a = accumulate_u64::<B>(&mut chunk);
        (acc, o1) = acc.overflowing_mul((B as u64).pow(BYTES as u32));
        (acc, o2) = acc.overflowing_add(a);
        overflow |= o1 | o2;

        i += BYTES;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}

#[cfg(not(target_feature = "sse4.1"))]
pub fn parse_u128<const B: u32, const MAX: u128>(bytes: &[u8]) -> Result<u128, ParseIntError> {
    const {
        assert!(B >= 2 && B <= 36, "base must be in 2..=36");
    }
    let limit = MAX.ilog(B as u128) as usize + 1;
    let len = bytes.len();

    if len == 0 {
        return Err(ParseIntError::Empty);
    }
    if len > limit {
        return Err(ParseIntError::TooManyDigits { limit });
    }

    if len <= 4 || B > 10 {
        return scalar_u128::<B, MAX>(bytes);
    }

    let rem = (len - 1) % 8 + 1;
    let mut acc = {
        let mut chunk = unsafe { load_partial(&bytes[..rem]) };
        let index = normalize::<B>(&mut chunk);
        if index < rem {
            return Err(ParseIntError::InvalidDigit { valid_up_to: index });
        }
        chunk <<= (8 - rem) << 3;
        accumulate::<B>(&mut chunk) as u128
    };
    let mut overflow = false;
    let mut o1;
    let mut o2;
    let mut i = rem;
    while i < len {
        let mut chunk = unsafe { bytes.as_ptr().add(i).cast::<u64>().read_unaligned() };
        let index = normalize::<B>(&mut chunk);
        if index < 8 {
            return Err(ParseIntError::InvalidDigit {
                valid_up_to: i + index,
            });
        }
        let a = accumulate::<B>(&mut chunk) as u128;
        (acc, o1) = acc.overflowing_mul((B as u128).pow(8));
        (acc, o2) = acc.overflowing_add(a);
        overflow |= o1 | o2;

        i += 8;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}

#[inline(always)]
#[cfg(target_feature = "sse4.1")]
pub fn parse_u128<const B: u32, const MAX: u128>(bytes: &[u8]) -> Result<u128, ParseIntError> {
    const {
        assert!(B >= 2 && B <= 36, "base must be in 2..=36");
    }
    let limit = MAX.ilog(B as u128) as usize + 1;
    let len = bytes.len();

    if len == 0 {
        return Err(ParseIntError::Empty);
    }
    if len > limit {
        return Err(ParseIntError::TooManyDigits { limit });
    }

    if len <= 4 {
        return scalar_u64::<B, { u64::MAX }>(bytes).map(|x| x as u128);
    }

    let rem = (len - 1) % 16 + 1;
    let mut acc = {
        let mut chunk = unsafe { load_partial(&bytes[..rem]) };
        let index = normalize::<B>(&mut chunk);
        if index < rem {
            return Err(ParseIntError::InvalidDigit { valid_up_to: index });
        }

        shift_left_bytes(&mut chunk, 16 - rem as u32);

        accumulate_u128::<B>(&mut chunk)
    };
    let mut overflow = false;
    let mut o1;
    let mut o2;
    let mut i = rem;
    while i < len {
        let mut chunk = unsafe { load_unaligned(bytes.as_ptr().add(i)) };
        let index = normalize::<B>(&mut chunk);
        if index < BYTES {
            return Err(ParseIntError::InvalidDigit {
                valid_up_to: i + index,
            });
        }
        let a = accumulate_u128::<B>(&mut chunk);
        (acc, o1) = acc.overflowing_mul((B as u128).pow(16));
        (acc, o2) = acc.overflowing_add(a);
        overflow |= o1 | o2;

        i += BYTES;
    }

    if overflow || acc > MAX {
        Err(ParseIntError::Overflow)
    } else {
        Ok(acc)
    }
}
