// SAFETY: this mod is only compiled if `#[cfg(target_arch = "x86_64")]`

use core::arch::x86_64::*;

pub const BYTES: usize = 16;

pub type Vector = __m128i;
pub type MoveMask = u16;

pub fn cmpeq(lhs: Vector, rhs: Vector) -> Vector {
    unsafe { _mm_cmpeq_epi8(lhs, rhs) }
}

pub fn and(lhs: Vector, rhs: Vector) -> Vector {
    unsafe { _mm_and_si128(lhs, rhs) }
}

pub fn movemask(vec: Vector) -> MoveMask {
    unsafe { _mm_movemask_epi8(vec) as MoveMask }
}

pub fn movemask_lowest_zero(mask: MoveMask) -> usize {
    mask.trailing_ones() as usize
}

pub unsafe fn load_aligned(ptr: *const u8) -> Vector {
    unsafe { _mm_load_si128(ptr.cast()) }
}

pub unsafe fn load_unaligned(ptr: *const u8) -> Vector {
    unsafe { _mm_loadu_si128(ptr.cast()) }
}

#[inline]
pub unsafe fn load_partial(bytes: &[u8]) -> Vector {
    use core::hint::unreachable_unchecked;

    let ptr = bytes.as_ptr();
    unsafe {
        match bytes.len() {
            0 => _mm_setzero_si128(),
            1 => _mm_set_epi32(0, 0, 0, ptr.read_unaligned() as i32),
            2 => _mm_set_epi32(0, 0, 0, ptr.cast::<u16>().read_unaligned() as i32),
            3 => _mm_set_epi32(
                0,
                0,
                0,
                (ptr.add(1).cast::<u16>().read_unaligned() as i32) << 8
                    | ptr.read_unaligned() as i32,
            ),
            4 => _mm_set_epi32(0, 0, 0, ptr.cast::<i32>().read_unaligned()),
            5 => _mm_set_epi32(
                0,
                0,
                ptr.add(4).read_unaligned() as i32,
                ptr.cast::<i32>().read_unaligned(),
            ),
            6 => _mm_set_epi32(
                0,
                0,
                ptr.add(4).cast::<u16>().read_unaligned() as i32,
                ptr.cast::<i32>().read_unaligned(),
            ),
            7 => _mm_set_epi32(
                0,
                0,
                (ptr.add(3).cast::<u32>().read_unaligned() >> 8) as i32,
                ptr.cast::<i32>().read_unaligned(),
            ),
            8 => _mm_set_epi32(
                0,
                0,
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            9 => _mm_set_epi32(
                0,
                ptr.add(8).read_unaligned() as i32,
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            10 => _mm_set_epi32(
                0,
                ptr.add(8).cast::<u16>().read_unaligned() as i32,
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            11 => _mm_set_epi32(
                0,
                (ptr.add(7).cast::<u32>().read_unaligned() >> 8) as i32,
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            12 => _mm_set_epi32(
                0,
                ptr.add(8).cast::<i32>().read_unaligned(),
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            13 => _mm_set_epi32(
                ptr.add(12).read_unaligned() as i32,
                ptr.add(8).cast::<i32>().read_unaligned(),
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            14 => _mm_set_epi32(
                ptr.add(12).cast::<u16>().read_unaligned() as i32,
                ptr.add(8).cast::<i32>().read_unaligned(),
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            15 => _mm_set_epi32(
                (ptr.add(11).cast::<u32>().read_unaligned() >> 8) as i32,
                ptr.add(8).cast::<i32>().read_unaligned(),
                ptr.add(4).cast::<i32>().read_unaligned(),
                ptr.cast::<i32>().read_unaligned(),
            ),
            16 => _mm_loadu_si128(ptr.cast()),
            _ => unreachable_unchecked(),
        }
    }
}

#[inline]
pub fn splat(value: u8) -> Vector {
    unsafe { _mm_set1_epi8(value as i8) }
}

#[inline]
pub fn shift_left_bytes(vec: &mut Vector, shift: u32) {
    unsafe {
        *vec = match shift {
            0 => *vec,
            1 => _mm_bslli_si128::<1>(*vec),
            2 => _mm_bslli_si128::<2>(*vec),
            3 => _mm_bslli_si128::<3>(*vec),
            4 => _mm_bslli_si128::<4>(*vec),
            5 => _mm_bslli_si128::<5>(*vec),
            6 => _mm_bslli_si128::<6>(*vec),
            7 => _mm_bslli_si128::<7>(*vec),
            8 => _mm_bslli_si128::<8>(*vec),
            9 => _mm_bslli_si128::<9>(*vec),
            10 => _mm_bslli_si128::<10>(*vec),
            11 => _mm_bslli_si128::<11>(*vec),
            12 => _mm_bslli_si128::<12>(*vec),
            13 => _mm_bslli_si128::<13>(*vec),
            14 => _mm_bslli_si128::<14>(*vec),
            15 => _mm_bslli_si128::<15>(*vec),
            _ => _mm_setzero_si128(),
        };
    }
}

fn to_u8x16(vec: __m128i) -> [u8; 16] {
    unsafe {
        let mut arr = [0; 16];
        _mm_storeu_si128(arr.as_mut_ptr().cast(), vec);
        arr
    }
}

fn to_u16x8(vec: __m128i) -> [u16; 8] {
    unsafe {
        let mut arr = [0; 8];
        _mm_storeu_si128(arr.as_mut_ptr().cast(), vec);
        arr
    }
}

#[inline]
pub fn normalize<const B: u32>(vec: &mut Vector) -> usize {
    unsafe {
        let valid = if B <= 10 {
            *vec = _mm_add_epi8(*vec, splat(0x50));
            _mm_cmplt_epi8(*vec, splat(B as u8 ^ 0x80))
        } else {
            let is_digit = _mm_cmplt_epi8(_mm_xor_si128(*vec, splat(0xb0)), splat(0x8a));

            let mut digit = _mm_and_si128(is_digit, *vec);
            let mut alpha = _mm_andnot_si128(is_digit, *vec);

            digit = _mm_add_epi8(digit, splat(0x50));
            alpha = _mm_or_si128(alpha, splat(0x20));
            alpha = _mm_add_epi8(alpha, splat(0x1f));
            let lt = _mm_cmplt_epi8(alpha, splat((B - 10) as u8 | 0x80));
            alpha = _mm_add_epi8(alpha, splat(10));
            *vec = _mm_blendv_epi8(alpha, digit, is_digit);
            _mm_or_si128(is_digit, lt)
        };

        *vec = _mm_xor_si128(*vec, splat(0x80));
        (!(_mm_movemask_epi8(valid) as u16)).trailing_zeros() as usize
    }
}

#[inline]
pub fn accumulate_u64<const B: u32>(vec: &mut Vector) -> u64 {
    assert!(
        B <= 16,
        "bases greater than 16 could overflow; use accumulate_u128 instead"
    );
    unsafe {
        let b2 = B * B;
        let b4 = b2 * b2;
        let b8 = b4 as u64 * b4 as u64;

        *vec = if cfg!(target_feature = "ssse3") {
            _mm_maddubs_epi16(*vec, _mm_set1_epi16(((1 << 8) | B) as i16))
        } else {
            let even = _mm_and_si128(*vec, _mm_set1_epi16(0x00ff));
            let odd = _mm_srli_epi16::<8>(*vec);
            _mm_add_epi16(_mm_mullo_epi16(even, _mm_set1_epi16(B as i16)), odd)
        };

        *vec = _mm_madd_epi16(*vec, _mm_set1_epi32(((1 << 16) | b2) as i32));

        // 16u32.pow(4) as i16 = 0 which would give wrong results
        if cfg!(target_feature = "sse4.1") && B <= 15 {
            *vec = _mm_packus_epi32(*vec, splat(0));
            *vec = _mm_madd_epi16(*vec, _mm_set_epi16(0, 0, 0, 0, 1, b4 as i16, 1, b4 as i16));
        }

        let chunks = to_u32x4(*vec);

        if cfg!(target_feature = "sse4.1") && B <= 15 {
            chunks[0] as u64 * b8 + chunks[1] as u64
        } else {
            ((chunks[0] as u64 * b4 as u64 + chunks[1] as u64) * b4 as u64 + chunks[2] as u64)
                * b4 as u64
                + chunks[3] as u64
        }
    }
}

#[inline]
pub fn accumulate_u128<const B: u32>(vec: &mut Vector) -> u128 {
    unsafe {
        let b2 = B * B;
        let b4 = b2 * b2;

        *vec = if cfg!(target_feature = "ssse3") {
            _mm_maddubs_epi16(*vec, _mm_set1_epi16(((1 << 8) | B) as i16))
        } else {
            let even = _mm_and_si128(*vec, _mm_set1_epi16(0x00ff));
            let odd = _mm_srli_epi16::<8>(*vec);
            _mm_add_epi16(_mm_mullo_epi16(even, _mm_set1_epi16(B as i16)), odd)
        };
        *vec = _mm_madd_epi16(*vec, _mm_set1_epi32(((1 << 16) | b2) as i32));

        let chunks = to_u32x4(*vec);
        ((chunks[0] as u128 * b4 as u128 + chunks[1] as u128) * b4 as u128 + chunks[2] as u128)
            * b4 as u128
            + chunks[3] as u128
    }
}

#[inline]
pub fn to_u32x4(vec: Vector) -> [u32; 4] {
    unsafe {
        let mut arr = [0; 4];
        _mm_storeu_epi8(arr.as_mut_ptr().cast(), vec);
        arr
    }
}
