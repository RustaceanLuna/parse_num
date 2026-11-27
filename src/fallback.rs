pub fn lowest_zero(vec: usize) -> usize {
    (if cfg!(target_endian = "little") {
        vec.trailing_zeros()
    } else {
        vec.leading_zeros()
    }) as usize
        >> 3
}

pub unsafe fn load_chunk(slice: &[u8]) -> u64 {
    unsafe { slice.as_ptr().cast::<u64>().read_unaligned() }
}

pub unsafe fn load_partial(slice: &[u8]) -> u64 {
    use core::hint::unreachable_unchecked;

    let ptr = slice.as_ptr();
    unsafe {
        match slice.len() {
            0 => 0,
            1 => slice[0] as u64,
            2 => ptr.cast::<u16>().read_unaligned() as u64,
            3 => {
                (ptr.add(1).cast::<u16>().read_unaligned() as u64) << 8
                    | ptr.read_unaligned() as u64
            }
            4 => ptr.cast::<u32>().read_unaligned() as u64,
            5 => {
                (ptr.add(1).cast::<u32>().read_unaligned() as u64) << 8
                    | ptr.read_unaligned() as u64
            }
            6 => {
                (ptr.add(2).cast::<u32>().read_unaligned() as u64) << 16
                    | ptr.cast::<u32>().read_unaligned() as u64
            }
            7 => {
                (ptr.add(3).cast::<u32>().read_unaligned() as u64) << 24
                    | ptr.cast::<u32>().read_unaligned() as u64
            }
            8 => ptr.cast::<u64>().read_unaligned(),
            _ => unreachable_unchecked(),
        }
        .to_le()
    }
}

pub fn normalize<const B: u32>(vec: &mut u64) -> usize {
    debug_assert!(
        B <= 10,
        "processing digits for bases with non numeric digits with SWAR is not \
        implemented; consider using scalar instead"
    );
    let x = u64::from_ne_bytes([16 - B as u8; _]);
    *vec ^= u64::from_ne_bytes([0x30; _]);
    let invalid = (*vec | (vec.wrapping_add(x))) & 0xf0f0f0f0f0f0f0f0;
    invalid.trailing_zeros() as usize >> 3
}

pub fn accumulate<const B: u32>(vec: &mut u64) -> u64 {
    const MASK2: u64 = 0x00ff00ff00ff00ff;
    const MASK4: u64 = 0x0000ffff0000ffff;

    let b2 = B * B;
    let b4 = b2 * b2;

    *vec = vec.wrapping_mul(((B as u64) << 8) | 1) >> 8;
    *vec = (*vec & MASK2).wrapping_mul(((b2 as u64) << 16) | 1) >> 16;
    (*vec & MASK4).wrapping_mul(((b4 as u64) << 32) | 1) >> 32
}
