#[cfg(not(target_arch = "x86_64"))]
use crate::fallback::lowest_zero;
#[cfg(target_arch = "x86_64")]
use crate::x86_64::{BYTES, load_aligned, load_unaligned};
use crate::x86_64::{and, cmpeq, movemask, movemask_lowest_zero, splat};
use core::ops::Range;

unsafe fn scalar(start: *const u8, end: *const u8) -> *const u8 {
    // SAFETY: caller must guarantee that bytes in `start`..`end` are valid for reads
    unsafe {
        let mut curr = start;
        while curr != end {
            if *curr != b'0' {
                break;
            }
            curr = curr.add(1);
        }
        curr
    }
}

#[cfg(not(target_arch = "x86_64"))]
unsafe fn find_raw(start: *const u8, end: *const u8) -> *const u8 {
    const BYTES: usize = usize::BITS as usize / 8;
    const ZEROS: usize = usize::from_ne_bytes([b'0'; _]);

    // SAFETY: caller must guarantee that bytes in `start`..`end` are valid for reads
    unsafe {
        let len = end.offset_from_unsigned(start);
        if len < BYTES {
            return scalar(start, end);
        }

        // SAFETY: `len` is at least `size_of::<usize>` (`BYTES`) if this code is reached
        let chunk = start.cast::<usize>().read_unaligned();
        if chunk != ZEROS {
            return start.add(lowest_zero(chunk ^ ZEROS));
        }

        // SAFETY: `start.align_offset(BYTES) < BYTES` and `len = end - start >= BYTES`
        // so `start + start.align_offset(BYTES) < end`
        let mut curr = start.add(start.align_offset(BYTES));
        while curr.wrapping_add(BYTES * 4) <= end {
            // unroll plz 🙏🙏🙏
            // SAEFTY: `curr` must be at least 4 `usize` away from `end` for the body to run
            // so the bytes we read are between them and are valid
            for _ in 0..4 {
                if curr.cast::<usize>().read() != ZEROS {
                    return curr.add(lowest_zero(curr.cast::<usize>().read() ^ ZEROS));
                }
                curr = curr.add(BYTES);
            }
        }

        while curr.wrapping_add(BYTES) <= end {
            // SAFETY: there must be at least `BYTES` bytes remaining for the body to run
            if curr.cast::<usize>().read() != ZEROS {
                return curr.add(lowest_zero(curr.cast::<usize>().read() ^ ZEROS));
            }
            curr = curr.add(BYTES);
        }

        curr = end.sub(BYTES);
        // SAFETY: `lowest_zero <= BYTES` so `curr + lowest_zero <= curr + BYTES = end`
        curr.add(lowest_zero(curr.cast::<usize>().read() ^ ZEROS))
    }
}

#[cfg(target_arch = "x86_64")]
unsafe fn find_raw(start: *const u8, end: *const u8) -> *const u8 {
    // SAFETY:
    // 1. Caller must guarantee that bytes in `start`..`end` are valid for reads
    // 2. This function is marked `#[cfg(target_arch = "x86_64")]`, and SSE2 is
    // guaranteed on x86 64
    unsafe {
        let zero = splat(b'0');

        let len = end.offset_from_unsigned(start);
        if len < BYTES {
            return scalar(start, end);
        }

        // SAFETY: `len` is at least `BYTES` if this code is reached
        let chunk = load_unaligned(start);
        let mut mask = movemask(cmpeq(chunk, zero));
        if mask != !0 {
            return start.add(movemask_lowest_zero(mask));
        }

        // SAFETY: `start.align_offset(BYTES) < BYTES` and `len = end - start >= BYTES`
        // so `start + start.align_offset(BYTES) < end`
        let mut curr = start.add(start.align_offset(BYTES));
        while curr.wrapping_add(BYTES * 4) <= end {
            // SAFETY: `curr` must be at least 4 `usize` away from `end` for the body to run,
            // so the bytes we read are between them and are valid
            let a = load_aligned(curr);
            let b = load_aligned(curr.add(BYTES));
            let c = load_aligned(curr.add(BYTES * 2));
            let d = load_aligned(curr.add(BYTES * 3));

            let eqa = cmpeq(a, zero);
            let eqb = cmpeq(b, zero);
            let eqc = cmpeq(c, zero);
            let eqd = cmpeq(d, zero);

            let eq1 = and(eqa, eqb);
            let eq2 = and(eqc, eqd);
            let eq3 = and(eq1, eq2);

            if movemask(eq3) != !0 {
                mask = movemask(eqa);
                if mask != !0 {
                    return curr.add(movemask_lowest_zero(mask));
                }
                mask = movemask(eqb);
                if mask != !0 {
                    return curr.add(BYTES + movemask_lowest_zero(mask));
                }
                mask = movemask(eqc);
                if mask != !0 {
                    return curr.add(BYTES * 2 + movemask_lowest_zero(mask));
                }
                mask = movemask(eqd);
                if mask != !0 {
                    return curr.add(BYTES * 3 + movemask_lowest_zero(mask));
                }
            }
            curr = curr.add(BYTES * 4);
        }

        // SAFETY: there must be at least `BYTES` bytes remaining for the body to run
        while curr.wrapping_add(BYTES) <= end {
            mask = movemask(cmpeq(load_aligned(curr), zero));
            if mask != !0 {
                return curr.add(movemask_lowest_zero(mask));
            }
            curr = curr.add(BYTES);
        }

        curr = end.sub(BYTES);
        mask = movemask(cmpeq(load_unaligned(curr), zero));

        // SAFETY: `movemask_lowest_zero <= BYTES` so
        // `curr + movemask_lowest_zero <= curr + BYTES = end`
        curr.add(movemask_lowest_zero(mask))
    }
}

/// Counts number of leading `b'0'` (numeric zero, not `b'\0'`, the null
/// character) bytes in `bytes`.
///
/// This function could be used along [`ParsePos`] or [`ParseNeg`] to skip
/// leading zeros that normally only [`Parse`] would handle.
///
/// # Examples
///
/// ```
/// use parse_num::count_leading_zeros;
///
/// assert_eq!(count_leading_zeros(b"01010"), 1);
/// assert_eq!(count_leading_zeros(b"000678"), 3);
/// assert_eq!(count_leading_zeros(b""), 0);
/// assert_eq!(count_leading_zeros(b"000000"), 6);
///
/// ```
pub fn count_leading_zeros(bytes: &[u8]) -> usize {
    let Range { start, end } = bytes.as_ptr_range();
    // SAFETY: `start` and `end` are the endpoints of `bytes`, so the addresses between
    // them point to bytes in `byte` and therefore are readable
    unsafe { find_raw(start, end).offset_from_unsigned(start) }
}
