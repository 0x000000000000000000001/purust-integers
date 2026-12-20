pub fn Data_Int_Bits_and(a: i64, b: i64) -> i64 {
    ((a as i32) & (b as i32)) as i64
}

pub fn Data_Int_Bits_or(a: i64, b: i64) -> i64 {
    ((a as i32) | (b as i32)) as i64
}

pub fn Data_Int_Bits_xor(a: i64, b: i64) -> i64 {
    ((a as i32) ^ (b as i32)) as i64
}

pub fn Data_Int_Bits_shl(a: i64, b: i64) -> i64 {
    (a as i32).wrapping_shl((b as u32) & 31) as i64
}

pub fn Data_Int_Bits_shr(a: i64, b: i64) -> i64 {
    (a as i32).wrapping_shr((b as u32) & 31) as i64
}

pub fn Data_Int_Bits_zshr(a: i64, b: i64) -> i64 {
    ((a as i32 as u32).wrapping_shr((b as u32) & 31)) as i32 as i64
}

pub fn Data_Int_Bits_complement(a: i64) -> i64 {
    (!(a as i32)) as i64
}
