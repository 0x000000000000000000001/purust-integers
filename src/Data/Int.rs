pub fn Data_Int_toStringAs(radix: i64, n: i64) -> String {
    assert!((2..=36).contains(&radix), "Data.Int: invalid Radix: {radix}");
    // Rust formats negative integers as their two's-complement bit pattern,
    // while JavaScript (and this library) expect a minus sign.
    let (sign, magnitude) = if n < 0 {
        ("-", n.unsigned_abs())
    } else {
        ("", n as u64)
    };
    let digits = match radix {
        10 => format!("{magnitude}"),
        16 => format!("{magnitude:x}"),
        8 => format!("{magnitude:o}"),
        2 => format!("{magnitude:b}"),
        _ => {
            const ALPHABET: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
            let base = radix as u64;
            let mut value = magnitude;
            let mut buf = Vec::with_capacity(64);
            if value == 0 {
                buf.push(b'0');
            } else {
                while value > 0 {
                    buf.push(ALPHABET[(value % base) as usize]);
                    value /= base;
                }
                buf.reverse();
            }
            // Safe because ALPHABET contains only ASCII bytes.
            String::from_utf8(buf).expect("ASCII radix digits")
        }
    };
    format!("{sign}{digits}")
}

pub fn Data_Int_toNumber(n: i64) -> f64 {
    n as f64
}

pub fn Data_Int_quot(a: i64, b: i64) -> i64 {
    let b32 = b as i32;
    if b32 == 0 {
        0
    } else {
        i64::from((a as i32).wrapping_div(b32))
    }
}

pub fn Data_Int_rem(a: i64, b: i64) -> i64 {
    let b32 = b as i32;
    if b32 == 0 {
        0
    } else {
        i64::from((a as i32).wrapping_rem(b32))
    }
}

fn js_int32(value: f64) -> i64 {
    // JavaScript's `| 0` truncates toward zero and wraps modulo 2^32.
    if !value.is_finite() {
        return 0;
    }
    let modulo = value.trunc().rem_euclid(4_294_967_296.0);
    let signed = if modulo >= 2_147_483_648.0 {
        modulo - 4_294_967_296.0
    } else {
        modulo
    };
    signed as i64
}

pub fn Data_Int_pow(a: i64, b: i64) -> i64 {
    // `Math.pow(x, y) | 0`, including negative exponents and int32 wrapping.
    js_int32((a as f64).powf(b as f64))
}

pub fn Data_Int_fromNumberImpl(
    just: purust_core::Func1<UnknownType, std::rc::Rc<Purs_Data_Maybe::Maybe>>,
    nothing: std::rc::Rc<Purs_Data_Maybe::Maybe>,
    num: f64,
) -> std::rc::Rc<Purs_Data_Maybe::Maybe> {
    if num.is_finite() && num.fract() == 0.0 && num >= (-2147483648.0) && num <= (2147483647.0) {
        let int_val = num as i64;
        just(crate::mk_int(int_val))
    } else {
        nothing.clone()
    }
}

pub fn Data_Int_fromStringAsImpl(
    just: purust_core::Func1<crate::UnknownType, std::rc::Rc<Purs_Data_Maybe::Maybe>>,
    nothing: std::rc::Rc<Purs_Data_Maybe::Maybe>,
    radix: i64,
    input: String,
) -> std::rc::Rc<Purs_Data_Maybe::Maybe> {
    // Radix is constructed by Data.Int.radix (2..=36). Rust's signed i32
    // parser enforces the same full ASCII-digit match and PureScript bounds
    // as the JS regular expression followed by parseInt and the int32 check.
    assert!((2..=36).contains(&radix), "Data.Int: invalid Radix");
    match i32::from_str_radix(&input, radix as u32) {
        Ok(value) => just(crate::mk_int(i64::from(value))),
        Err(_) => nothing,
    }
}
