#![no_main]

use libfuzzer_sys::fuzz_target;
use parse_num::ParseInt;

fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }

    let (b0, b1) = (data[0], data[1]);
    let mut data = &data[2..];
    let base = b0 as u32 % 35 + 2;

    let max_len = u128::MAX.ilog(base as u128) as usize + 1;
    let len = b1 as usize % (max_len + 5);
    data = &data[..data.len().min(len)];

    if let Ok(string) = str::from_utf8(data) {
        let mine = u128::parse_rt(data, base);
        let std = u128::from_str_radix(string, base);
        match (mine, std) {
            (Ok(mine), Ok(std)) => assert_eq!(mine, std),
            (Err(_), Err(_)) => (),
            (mine, std) => panic!("mismatch: mine = {:?}, std = {:?}", mine, std),
        }
    }
});
