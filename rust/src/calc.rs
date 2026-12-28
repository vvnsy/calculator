use std::cmp::Ordering;

use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

const MAX_FACTORIAL: u32 = 1000;
const MAX_INT_POWER_DIGITS: f64 = 4000.0;

mod ucrt {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *const c_void;
    }

    type F1 = unsafe extern "C" fn(f64) -> f64;
    type F2 = unsafe extern "C" fn(f64, f64) -> f64;

    pub struct Lib {
        pub sin: F1,
        pub cos: F1,
        pub tan: F1,
        pub asin: F1,
        pub acos: F1,
        pub atan: F1,
        pub atan2: F2,
        pub sinh: F1,
        pub cosh: F1,
        pub tanh: F1,
        pub exp: F1,
        pub log: F1,
        pub log2: F1,
        pub log10: F1,
        pub cbrt: F1,
        pub pow: F2,
        pub fmod: F2,
    }

    unsafe fn sym<T>(h: *mut c_void, name: &[u8]) -> T {
        let p = GetProcAddress(h, name.as_ptr());
        assert!(!p.is_null(), "missing ucrt symbol");
        std::mem::transmute_copy(&p)
    }

    pub fn get() -> Option<&'static Lib> {
        static LIB: OnceLock<Option<Lib>> = OnceLock::new();
        LIB.get_or_init(|| unsafe {
            let mut name: Vec<u16> = "ucrtbase.dll".encode_utf16().collect();
            name.push(0);
            let h = LoadLibraryW(name.as_ptr());
            if h.is_null() {
                return None;
            }
            Some(Lib {
                sin: sym(h, b"sin\0"),
                cos: sym(h, b"cos\0"),
                tan: sym(h, b"tan\0"),
                asin: sym(h, b"asin\0"),
                acos: sym(h, b"acos\0"),
                atan: sym(h, b"atan\0"),
                atan2: sym(h, b"atan2\0"),
                sinh: sym(h, b"sinh\0"),
                cosh: sym(h, b"cosh\0"),
                tanh: sym(h, b"tanh\0"),
                exp: sym(h, b"exp\0"),
                log: sym(h, b"log\0"),
                log2: sym(h, b"log2\0"),
                log10: sym(h, b"log10\0"),
                cbrt: sym(h, b"cbrt\0"),
                pow: sym(h, b"pow\0"),
                fmod: sym(h, b"fmod\0"),
            })
        }).as_ref()
    }
}

pub fn u_sin(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.sin)(x) }, None => x.sin() }
}
pub fn u_cos(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.cos)(x) }, None => x.cos() }
}
pub fn u_tan(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.tan)(x) }, None => x.tan() }
}
pub fn u_asin(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.asin)(x) }, None => x.asin() }
}
pub fn u_acos(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.acos)(x) }, None => x.acos() }
}
pub fn u_atan(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.atan)(x) }, None => x.atan() }
}
pub fn u_atan2(y: f64, x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.atan2)(y, x) }, None => y.atan2(x) }
}
pub fn u_sinh(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.sinh)(x) }, None => x.sinh() }
}
pub fn u_cosh(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.cosh)(x) }, None => x.cosh() }
}
pub fn u_tanh(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.tanh)(x) }, None => x.tanh() }
}
pub fn u_exp(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.exp)(x) }, None => x.exp() }
}
pub fn u_ln(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.log)(x) }, None => x.ln() }
}
pub fn u_log2(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.log2)(x) }, None => x.log2() }
}
pub fn u_log10(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.log10)(x) }, None => x.log10() }
}
pub fn u_cbrt(x: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.cbrt)(x) }, None => x.cbrt() }
}
pub fn u_pow(x: f64, y: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.pow)(x, y) }, None => x.powf(y) }
}
pub fn u_fmod(x: f64, y: f64) -> f64 {
    match ucrt::get() { Some(l) => unsafe { (l.fmod)(x, y) }, None => x % y }
}

#[derive(Clone, Debug)]
pub enum Value {
    Int(BigInt),
    Float(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMode {
    Rad,
    Deg,
}

#[derive(Debug, Clone)]
pub enum CalcErr {
    Msg(String),
    Domain,
    ZeroDiv,
    Overflow,
}

type R<T> = Result<T, CalcErr>;

fn msg<T>(s: impl Into<String>) -> R<T> {
    Err(CalcErr::Msg(s.into()))
}

fn int_msg<T>(s: impl Into<String>) -> Result<T, String> {
    Err(s.into())
}

impl Value {
    fn to_f64(&self) -> R<f64> {
        match self {
            Value::Int(n) => int_to_f64(n),
            Value::Float(f) => Ok(*f),
        }
    }
}

fn is_zero(v: &Value) -> bool {
    match v {
        Value::Int(n) => n.is_zero(),
        Value::Float(f) => *f == 0.0,
    }
}

fn finite(v: Value) -> R<Value> {
    match v {
        Value::Float(f) if !f.is_finite() => Err(CalcErr::Overflow),
        other => Ok(other),
    }
}

fn neg_value(v: &Value) -> Value {
    match v {
        Value::Int(n) => Value::Int(-n),
        Value::Float(f) => Value::Float(-f),
    }
}

fn pow2(n: i32) -> f64 {
    if (-1022..=1023).contains(&n) {
        f64::from_bits(((n + 1023) as u64) << 52)
    } else if (-1074..-1022).contains(&n) {
        f64::from_bits(1u64 << (n + 1074))
    } else if n > 1023 {
        f64::INFINITY
    } else {
        0.0
    }
}

fn frexp_pos(x: f64) -> (f64, i32) {
    // x must be finite and > 0. Returns (m, e) with x = m * 2^e, 0.5 <= m < 1.
    let bits = x.to_bits();
    let exp_bits = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if exp_bits == 0 {
        let (m, e) = frexp_pos(x * pow2(54));
        return (m, e - 54);
    }
    let e = exp_bits - 1022;
    let m = 0.5 + (frac as f64) / ((1u64 << 53) as f64);
    (m, e)
}

/// Correctly rounded conversion of a positive rational a/b to the nearest f64
/// (round-half-to-even), with overflow reported as `Overflow`.
fn ratio_to_f64_abs(a: &BigInt, b: &BigInt, negative: bool) -> R<f64> {
    if a.is_zero() {
        return Ok(if negative { -0.0 } else { 0.0 });
    }
    let ba = a.bits() as i64;
    let bb = b.bits() as i64;
    let k = ba - bb;
    let ge = if k >= 0 {
        a >= &(b << (k as usize))
    } else {
        &(a << ((-k) as usize)) >= b
    };
    let e = if ge { k } else { k - 1 };
    if e > 1023 {
        return Err(CalcErr::Overflow);
    }
    let mut bits: u64;
    if e >= -1022 {
        let shift = 52 - e;
        let (num, den) = if shift >= 0 {
            (a << (shift as usize), b.clone())
        } else {
            (a.clone(), b << ((-shift) as usize))
        };
        let (qq, rr) = num.div_rem(&den);
        let twice = &rr << 1usize;
        let up = twice > den || (twice == den && qq.is_odd());
        let mut qv = qq + if up { BigInt::one() } else { BigInt::zero() };
        let mut ee = e;
        let limit = BigInt::one() << 53usize;
        if qv == limit {
            qv >>= 1usize;
            ee += 1;
            if ee > 1023 {
                return Err(CalcErr::Overflow);
            }
        }
        let mant = qv.to_u64().unwrap() - (1u64 << 52);
        bits = (((ee + 1023) as u64) << 52) | mant;
    } else {
        let num = a << 1074usize;
        let (qq, rr) = num.div_rem(b);
        let twice = &rr << 1usize;
        let up = twice > *b || (twice == *b && qq.is_odd());
        let qv = qq + if up { BigInt::one() } else { BigInt::zero() };
        let raw = qv.to_u64().unwrap();
        if raw >= (1u64 << 52) {
            bits = 1u64 << 52; // rounded up to the smallest normal number
        } else {
            bits = raw;
        }
    }
    if negative {
        bits |= 1u64 << 63;
    }
    Ok(f64::from_bits(bits))
}

fn ratio_to_f64(a: &BigInt, b: &BigInt) -> R<f64> {
    let negative = (a.sign() == Sign::Minus) ^ (b.sign() == Sign::Minus);
    let aa = a.abs();
    let bb = b.abs();
    ratio_to_f64_abs(&aa, &bb, negative)
}

fn int_to_f64(n: &BigInt) -> R<f64> {
    if let Some(v) = n.to_i64() {
        return Ok(v as f64);
    }
    let one = BigInt::one();
    ratio_to_f64_abs(&n.abs(), &one, n.sign() == Sign::Minus)
}

fn float_to_bigint_trunc(x: f64) -> BigInt {
    if !x.is_finite() || x == 0.0 {
        return BigInt::zero();
    }
    let negative = x.is_sign_negative();
    let bits = x.abs().to_bits();
    let exp_bits = ((bits >> 52) & 0x7ff) as i32;
    if exp_bits == 0 {
        return BigInt::zero();
    }
    let e = exp_bits - 1023;
    if e < 0 {
        return BigInt::zero();
    }
    let frac = bits & ((1u64 << 52) - 1);
    let mut sig = BigInt::from((1u64 << 52) | frac);
    if e >= 52 {
        sig <<= (e - 52) as usize;
    } else {
        sig >>= (52 - e) as usize;
    }
    if negative {
        -sig
    } else {
        sig
    }
}

fn compare_values(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Float(x), Value::Float(y)) => {
            if *x < *y {
                Ordering::Less
            } else if *x > *y {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
        (Value::Int(x), Value::Float(y)) => compare_bigint_float_exact(x, *y),
        (Value::Float(_), Value::Int(_)) => compare_values(b, a).reverse(),
    }
}

fn compare_bigint_float_exact(x: &BigInt, y: f64) -> Ordering {
    if y.is_nan() {
        return Ordering::Greater;
    }
    if y.is_infinite() {
        return if y > 0.0 { Ordering::Less } else { Ordering::Greater };
    }
    let negative = y.is_sign_negative();
    let bits = y.abs().to_bits();
    let exp_bits = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    let (sig, e) = if exp_bits == 0 {
        (frac, -1022 - 52)
    } else {
        ((1u64 << 52) | frac, exp_bits - 1023 - 52)
    };
    if sig == 0 {
        return x.cmp(&BigInt::zero());
    }
    let neg = if negative { -BigInt::from(sig) } else { BigInt::from(sig) };
    let scaled = if e >= 0 { neg << (e as usize) } else { neg };
    let denom = if e < 0 { BigInt::one() << ((-e) as usize) } else { BigInt::one() };
    // Compare x with scaled/denom => x*denom vs scaled
    let lhs = if e < 0 { x * &denom } else { x.clone() };
    lhs.cmp(&scaled)
}

/// Python's float `%` (sign of the divisor).
fn py_float_rem(vx: f64, wx: f64) -> f64 {
    let mut m = u_fmod(vx, wx);
    if m != 0.0 {
        if (wx < 0.0) != (m < 0.0) {
            m += wx;
        }
    } else {
        m = 0.0_f64.copysign(wx);
    }
    m
}

/// Python's float divmod: returns (floordiv, remainder).
fn py_float_divmod(vx: f64, wx: f64) -> (f64, f64) {
    let mut m = u_fmod(vx, wx);
    let mut div = (vx - m) / wx;
    if m != 0.0 {
        if (wx < 0.0) != (m < 0.0) {
            m += wx;
            div -= 1.0;
        }
    } else {
        m = 0.0_f64.copysign(wx);
    }
    let floordiv;
    if div != 0.0 {
        let mut fd = div.floor();
        if div - fd > 0.5 {
            fd += 1.0;
        }
        floordiv = fd;
    } else {
        floordiv = 0.0_f64.copysign(vx / wx);
    }
    (floordiv, m)
}
#[derive(Clone, Copy)]
enum LogKind {
    Ln,
    Log2,
    Log10,
}

fn log_func(kind: LogKind, x: f64) -> f64 {
    match kind {
        LogKind::Ln => u_ln(x),
        LogKind::Log2 => u_log2(x),
        LogKind::Log10 => u_log10(x),
    }
}

/// Mirrors CPython's _PyLong_Frexp for positive ints: returns (m, e) with
/// n ~= m * 2**e and 0.5 <= m < 1.
fn frexp_bigint(n: &BigInt) -> (f64, i64) {
    let bits = n.bits();
    if bits <= 53 {
        let v = n.to_u64().unwrap();
        let q = v << (53 - bits);
        let f = (q as f64) / ((1u64 << 53) as f64);
        return (f, bits as i64);
    }
    let shift = bits - 53;
    let (top, rem) = n.div_rem(&(BigInt::one() << (shift as usize)));
    let mut q = top.to_u64().unwrap();
    let half = BigInt::one() << ((shift - 1) as usize);
    let up = rem > half || (rem == half && (q & 1) == 1);
    let mut e = bits as i64;
    if up {
        q += 1;
        if q == (1u64 << 53) {
            q >>= 1;
            e += 1;
        }
    }
    let f = (q as f64) / ((1u64 << 53) as f64);
    (f, e)
}

/// math.log / math.log2 / math.log10 for a positive arbitrary-size integer.
fn log_bigint(n: &BigInt, kind: LogKind) -> R<f64> {
    if let Ok(x) = int_to_f64(n) {
        return Ok(log_func(kind, x));
    }
    let (f, e) = frexp_bigint(n);
    let result = log_func(kind, 2.0).mul_add(e as f64, log_func(kind, f));
    Ok(result)
}

struct DL {
    hi: f64,
    lo: f64,
}

fn dl_fast_sum(a: f64, b: f64) -> DL {
    let x = a + b;
    let y = (a - x) + b;
    DL { hi: x, lo: y }
}

fn dl_mul(x: f64, y: f64) -> DL {
    let z = x * y;
    let zz = x.mul_add(y, -z);
    DL { hi: z, lo: zz }
}

/// Port of CPython's math.hypot vector_norm (compensated summation + FMA).
fn vector_norm(mut vec: Vec<f64>, max: f64) -> f64 {
    if max == 0.0 || vec.len() <= 1 {
        return max;
    }
    let (_, max_e) = frexp_pos(max);
    if max_e < -1023 {
        for v in vec.iter_mut() {
            *v /= f64::MIN_POSITIVE;
        }
        return f64::MIN_POSITIVE * vector_norm(vec, max / f64::MIN_POSITIVE);
    }
    let scale = pow2(-max_e);
    let mut csum = 1.0_f64;
    let mut frac1 = 0.0_f64;
    let mut frac2 = 0.0_f64;
    for v in vec {
        let x = v * scale;
        let pr = dl_mul(x, x);
        let sm = dl_fast_sum(csum, pr.hi);
        csum = sm.hi;
        frac1 += pr.lo;
        frac2 += sm.lo;
    }
    let mut h = (csum - 1.0 + (frac1 + frac2)).sqrt();
    let pr = dl_mul(-h, h);
    let sm = dl_fast_sum(csum, pr.hi);
    csum = sm.hi;
    frac1 += pr.lo;
    frac2 += sm.lo;
    let x = csum - 1.0 + (frac1 + frac2);
    h += x / (2.0 * h);
    h / scale
}

/// Python's format(x, ".Pg") for finite x.
pub fn py_format_g(x: f64, precision: usize) -> String {
    if x.is_nan() {
        return "nan".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    if ax == 0.0 {
        return if neg { "-0".to_string() } else { "0".to_string() };
    }
    let sci = format!("{:.*e}", precision - 1, ax);
    let (mant, exp_str) = sci.split_once('e').unwrap();
    let exp: i32 = exp_str.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let trimmed = digits.trim_end_matches('0');
    let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
    let sign = if neg { "-" } else { "" };
    if exp >= -4 && exp < precision as i32 {
        let pos = exp + 1;
        if pos <= 0 {
            format!("{}0.{}{}", sign, "0".repeat((-pos) as usize), trimmed)
        } else if pos as usize >= trimmed.len() {
            format!("{}{}{}", sign, trimmed, "0".repeat(pos as usize - trimmed.len()))
        } else {
            format!("{}{}.{}", sign, &trimmed[..pos as usize], &trimmed[pos as usize..])
        }
    } else {
        let esign = if exp < 0 { '-' } else { '+' };
        let ea = exp.abs();
        let body = if trimmed.len() > 1 {
            format!("{}.{}", &trimmed[..1], &trimmed[1..])
        } else {
            trimmed.to_string()
        };
        let e_txt = if ea < 10 {
            format!("e{}0{}", esign, ea)
        } else {
            format!("e{}{}", esign, ea)
        };
        format!("{}{}{}", sign, body, e_txt)
    }
}

fn format_big_int(n: &BigInt) -> String {
    let sign = if n.sign() == Sign::Minus { "-" } else { "" };
    let s = n.abs().to_str_radix(10);
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut rounded = s.clone();
    if len > 12 {
        let d13 = bytes[12] - b'0';
        let rest_nonzero = bytes[13..].iter().any(|&b| b != b'0');
        let d12 = bytes[11] - b'0';
        let up = d13 > 5 || (d13 == 5 && (rest_nonzero || d12 % 2 == 1));
        if up {
            let mut v: Vec<u8> = bytes[..12].to_vec();
            let mut carry = true;
            for i in (0..v.len()).rev() {
                if carry {
                    if v[i] == b'9' {
                        v[i] = b'0';
                    } else {
                        v[i] += 1;
                        carry = false;
                    }
                }
            }
            if carry {
                return format!("{}1e{}", sign, len);
            }
            rounded = String::from_utf8(v).unwrap();
        } else {
            rounded = s[..12].to_string();
        }
    }
    let mant = rounded.trim_end_matches('0');
    let mant = if mant.len() > 1 {
        format!("{}.{}", &mant[..1], &mant[1..])
    } else {
        mant.to_string()
    };
    format!("{}{}e{}", sign, mant, len - 1)
}

fn clean_exponent(text: &str) -> String {
    if let Some(idx) = text.find('e') {
        let (m, e) = text.split_at(idx);
        let e = &e[1..];
        let (sign, digits) = if let Some(r) = e.strip_prefix('-') {
            ("-", r)
        } else if let Some(r) = e.strip_prefix('+') {
            ("", r)
        } else {
            ("", e)
        };
        let digits = digits.trim_start_matches('0');
        let digits = if digits.is_empty() { "0" } else { digits };
        format!("{}e{}{}", m, sign, digits)
    } else {
        text.to_string()
    }
}

fn format_float(x: f64) -> String {
    if x.is_nan() {
        return "не число".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "бесконечность".to_string() } else { "-бесконечность".to_string() };
    }
    if x == 0.0 {
        return "0".to_string();
    }
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e16 {
        return float_to_bigint_trunc(x).to_string();
    }
    clean_exponent(&py_format_g(x, 12))
}

pub fn format_result(value: &Value) -> String {
    match value {
        Value::Int(n) => {
            if n.bits() <= 100 {
                n.to_string()
            } else {
                format_big_int(n)
            }
        }
        Value::Float(x) => format_float(*x),
    }
}

fn pow10_big(k: u32) -> BigInt {
    BigInt::from(10u8).pow(k)
}

/// Split Debug/Display decimal representation of a finite float into
/// (negative, coefficient digits, exponent) with value = +/- digits * 10^exp.
fn split_float_decimal(f: f64) -> (bool, String, i32) {
    let s = format!("{:?}", f);
    let neg = s.starts_with('-');
    let s = s.trim_start_matches('-');
    let (mant, exp_part) = match s.find(|c| c == 'e' || c == 'E') {
        Some(i) => (&s[..i], s[i + 1..].parse::<i32>().unwrap_or(0)),
        None => (s, 0),
    };
    let (ip, fp) = match mant.split_once('.') {
        Some((a, b)) => (a, b),
        None => (mant, ""),
    };
    let raw = format!("{}{}", ip, fp);
    let exp = exp_part - fp.len() as i32;
    let stripped = raw.trim_start_matches('0');
    let digits = if stripped.is_empty() { "0".to_string() } else { stripped.to_string() };
    (neg, digits, exp)
}

/// Quantize a finite float to a multiple of 10^qexp using 60-digit decimal
/// context and ROUND_HALF_UP, as the original round() does.
fn decimal_quantize_float(f: f64, qexp: i32) -> f64 {
    if f == 0.0 {
        return f;
    }
    let (neg, digits, e) = split_float_decimal(f);
    let d: i64 = qexp as i64 - e as i64;
    let sign = if neg { "-" } else { "" };
    if d <= 0 {
        let extra = (-d) as usize;
        let total = digits.len() + extra;
        if total > 60 {
            return f;
        }
        let s = format!("{}{}{}e{}", sign, digits, "0".repeat(extra), qexp);
        return s.parse::<f64>().unwrap_or(f);
    }
    let d = d as usize;
    let q: String;
    if d >= digits.len() {
        if d <= 18 {
            let c: u128 = digits.parse().unwrap_or(0);
            let ten = 10u128.pow(d as u32);
            q = if c.saturating_mul(2) >= ten { "1".to_string() } else { "0".to_string() };
        } else {
            q = "0".to_string();
        }
    } else {
        let cut = digits.len() - d;
        let prefix: u128 = digits[..cut].parse().unwrap_or(0);
        let suffix: u128 = digits[cut..].parse().unwrap_or(0);
        let ten = 10u128.pow(d as u32);
        let mut qv = prefix;
        if suffix.saturating_mul(2) >= ten {
            qv += 1;
        }
        q = qv.to_string();
    }
    let count = if q == "0" { 1 } else { q.len() };
    if count > 60 {
        return f;
    }
    let s = format!("{}{}e{}", sign, q, qexp);
    s.parse::<f64>().unwrap_or(f)
}

fn calc_round_impl(x: &Value, ndigits: &Value) -> R<Value> {
    let nd: BigInt = match ndigits {
        Value::Int(n) => n.clone(),
        Value::Float(f) => {
            if f.is_finite() && f.fract() == 0.0 {
                float_to_bigint_trunc(*f)
            } else {
                return msg("второй аргумент round() должен быть целым числом");
            }
        }
    };
    match x {
        Value::Int(n) => {
            if nd >= BigInt::zero() {
                return Ok(x.clone());
            }
            let k = -&nd;
            let digits = n.abs().to_str_radix(10).len() as u64;
            if k > BigInt::from(digits + 1) {
                return Ok(Value::Int(BigInt::zero()));
            }
            let factor = pow10_big(k.to_u32().unwrap());
            let (q, r) = n.abs().div_rem(&factor);
            let mut q2 = q;
            if (&r << 1usize) >= factor {
                q2 += 1;
            }
            let mut result = q2 * factor;
            if n.sign() == Sign::Minus {
                result = -result;
            }
            Ok(Value::Int(result))
        }
        Value::Float(f) => {
            if nd > BigInt::from(15) {
                return Ok(Value::Float(*f));
            }
            if !f.is_finite() {
                return Ok(Value::Float(*f));
            }
            if nd < BigInt::from(-308) {
                return Ok(Value::Float(0.0));
            }
            let n = nd.to_i32().unwrap();
            Ok(Value::Float(decimal_quantize_float(*f, -n)))
        }
    }
}
#[derive(Clone, Debug)]
enum TokKind {
    Number(Value),
    Ident(String),
    Op(String),
    LParen,
    RParen,
    Comma,
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: TokKind,
    #[allow(dead_code)]
    pos: usize,
}

fn fmt_float_py_repr(x: f64) -> String {
    // Close approximation of Python's str(float); only used in rare syntax error texts.
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".to_string() } else { "0.0".to_string() };
    }
    let s = format!("{:?}", x);
    s
}

impl Token {
    fn display(&self) -> String {
        match &self.kind {
            TokKind::Number(Value::Int(n)) => n.to_string(),
            TokKind::Number(Value::Float(f)) => fmt_float_py_repr(*f),
            TokKind::Ident(s) | TokKind::Op(s) => s.clone(),
            TokKind::LParen => "(".to_string(),
            TokKind::RParen => ")".to_string(),
            TokKind::Comma => ",".to_string(),
            TokKind::End => String::new(),
        }
    }
}

/// Value of a Unicode decimal digit (category Nd), matching what Python's
/// int()/float() accept in numeric literals. Returns None for non-decimal chars.
fn py_digit_value(c: char) -> Option<u32> {
    const ZEROS: &[u32] = &[
        0x0030, 0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6,
        0x0C66, 0x0CE6, 0x0D66, 0x0DE6, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0,
        0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620,
        0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10, 0x104A0, 0x10D30,
        0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650, 0x116C0,
        0x11730, 0x118E0, 0x11950, 0x11C50, 0x11D50, 0x11DA0, 0x16A60, 0x16AC0, 0x16B50,
        0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6, 0x1E140, 0x1E2F0, 0x1E4F0, 0x1E950,
        0x1FBF0,
    ];
    let v = c as u32;
    for &z in ZEROS {
        if v >= z && v < z + 10 {
            return Some(v - z);
        }
    }
    None
}

/// Python's str.isdigit(): Unicode decimal digits plus the exact set of
/// non-decimal characters that carry the Unicode "digit" property
/// (superscript/subscript/circled/comma digits, etc.; excluding fractions and
/// ordinary numeric symbols such as Roman numerals).
fn is_py_digit(c: char) -> bool {
    py_digit_value(c).is_some()
        || matches!(
            c,
            '\u{00B2}'
                | '\u{00B3}'
                | '\u{00B9}'
                | '\u{1369}'..='\u{1371}'
                | '\u{19DA}'
                | '\u{2070}'
                | '\u{2074}'..='\u{2079}'
                | '\u{2080}'..='\u{2089}'
                | '\u{2460}'..='\u{2468}'
                | '\u{2474}'..='\u{247C}'
                | '\u{2488}'..='\u{2490}'
                | '\u{24EA}'
                | '\u{24F5}'..='\u{24FD}'
                | '\u{24FF}'
                | '\u{2776}'..='\u{277E}'
                | '\u{2780}'..='\u{2788}'
                | '\u{278A}'..='\u{2792}'
                | '\u{10A40}'..='\u{10A43}'
                | '\u{10E60}'..='\u{10E68}'
                | '\u{11052}'..='\u{1105A}'
                | '\u{1F100}'..='\u{1F10A}'
        )
}

fn normalize_py_float(lex: &str) -> String {
    let (mant, exp) = match lex.find(['e', 'E']) {
        Some(i) => (&lex[..i], &lex[i..]),
        None => (lex, ""),
    };
    let mut m = mant.to_string();
    if m.starts_with('.') {
        m.insert(0, '0');
    }
    if m.ends_with('.') {
        m.push('0');
    }
    format!("{}{}", m, exp)
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut tokens: Vec<Token> = Vec::new();
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == 'π' {
            tokens.push(Token { kind: TokKind::Ident("pi".to_string()), pos: i });
            i += 1;
            continue;
        }
        let repl = match ch {
            '×' => Some('*'),
            '÷' => Some('/'),
            '−' => Some('-'),
            '–' => Some('-'),
            _ => None,
        };
        if let Some(r) = repl {
            tokens.push(Token { kind: TokKind::Op(r.to_string()), pos: i });
            i += 1;
            continue;
        }
        let number_start = is_py_digit(ch) || (ch == '.' && i + 1 < n && is_py_digit(chars[i + 1]));
        if number_start {
            let start = i;
            let mut is_float = false;
            while i < n && is_py_digit(chars[i]) {
                i += 1;
            }
            if i < n && chars[i] == '.' {
                is_float = true;
                i += 1;
                while i < n && is_py_digit(chars[i]) {
                    i += 1;
                }
            }
            if i < n && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < n && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < n && is_py_digit(chars[j]) {
                    is_float = true;
                    i = j;
                    while i < n && is_py_digit(chars[i]) {
                        i += 1;
                    }
                }
            }
            let lexeme: String = chars[start..i].iter().collect();
            if lexeme.chars().count() > 4000 {
                return int_msg("слишком большое число");
            }
            let value = if is_float {
                // Python's float() accepts any Unicode decimal digits; map them to ASCII.
                let mut ascii = String::with_capacity(lexeme.len());
                for c in lexeme.chars() {
                    if let Some(d) = py_digit_value(c) {
                        ascii.push((b'0' + d as u8) as char);
                    } else if matches!(c, '.' | 'e' | 'E' | '+' | '-') {
                        ascii.push(c);
                    } else {
                        return int_msg(format!("некорректное число «{}»", lexeme));
                    }
                }
                let norm = normalize_py_float(&ascii);
                match norm.parse::<f64>() {
                    Ok(v) => {
                        if v.is_infinite() {
                            return int_msg("слишком большое число");
                        }
                        Value::Float(v)
                    }
                    Err(_) => return int_msg(format!("некорректное число «{}»", lexeme)),
                }
            } else {
                let mut v = BigInt::zero();
                let mut ok = true;
                for c in lexeme.chars() {
                    match py_digit_value(c) {
                        Some(d) => {
                            v = v * 10u8 + d;
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    Value::Int(v)
                } else {
                    return int_msg(format!("некорректное число «{}»", lexeme));
                }
            };
            tokens.push(Token { kind: TokKind::Number(value), pos: start });
            continue;
        }
        // Python's isalpha() covers Unicode letters (L*) only; Rust's
        // is_alphabetic() also includes letter-numbers (Nl, e.g. Roman numerals),
        // which the original tokenizer rejects as invalid symbols.
        if (ch.is_alphabetic() && !ch.is_numeric()) || ch == '_' {
            let start = i;
            while i < n && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
            tokens.push(Token { kind: TokKind::Ident(name), pos: start });
            continue;
        }
        if i + 1 < n {
            let two: String = chars[i..i + 2].iter().collect();
            if two == "**" || two == "//" {
                tokens.push(Token { kind: TokKind::Op(two), pos: i });
                i += 2;
                continue;
            }
        }
        if "+-*/%^!".contains(ch) {
            tokens.push(Token { kind: TokKind::Op(ch.to_string()), pos: i });
            i += 1;
            continue;
        }
        if ch == '(' {
            tokens.push(Token { kind: TokKind::LParen, pos: i });
        } else if ch == ')' {
            tokens.push(Token { kind: TokKind::RParen, pos: i });
        } else if ch == ',' {
            tokens.push(Token { kind: TokKind::Comma, pos: i });
        } else {
            return int_msg(format!("недопустимый символ «{}»", ch));
        }
        i += 1;
    }
    tokens.push(Token { kind: TokKind::End, pos: n });
    Ok(tokens)
}

/// The original raises RecursionError once the interpreter's recursion limit
/// (1000 frames) is exceeded during parsing, and evaluate() maps it to
/// "выражение слишком сложное". We count the same conceptual frames as the
/// Python parser (parse + expr/term/unary/power/postfix/primary calls).
const RECURSION_LIMIT: usize = 995;

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    calc: &'a Calculator,
    frames: usize,
}

fn too_complex<T>() -> R<T> {
    msg("выражение слишком сложное (слишком глубокая вложенность)")
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>, calc: &'a Calculator) -> Self {
        // 1 = the frame of parse() itself, as in the Python call stack.
        Parser { tokens, pos: 0, calc, frames: 1 }
    }

    fn enter(&mut self) -> R<()> {
        self.frames += 1;
        if self.frames > RECURSION_LIMIT {
            self.frames -= 1;
            return too_complex();
        }
        Ok(())
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        self.pos += 1;
        t
    }

    fn is_op(&self, ops: &[&str]) -> bool {
        match &self.peek().kind {
            TokKind::Op(o) => ops.iter().any(|x| *x == o),
            _ => false,
        }
    }

    fn parse(&mut self) -> R<Value> {
        if matches!(self.peek().kind, TokKind::End) {
            return msg("пустое выражение");
        }
        let value = self.expr()?;
        let token = self.peek().clone();
        match &token.kind {
            TokKind::End => Ok(value),
            TokKind::RParen => msg("лишняя закрывающая скобка"),
            _ => msg(format!("неожиданный элемент «{}»", token.display())),
        }
    }

    fn expr(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.expr_inner();
        self.frames -= 1;
        r
    }

    fn expr_inner(&mut self) -> R<Value> {
        let mut value = self.term()?;
        while self.is_op(&["+", "-"]) {
            let op = self.advance();
            let op_text = match &op.kind {
                TokKind::Op(o) => o.clone(),
                _ => unreachable!(),
            };
            let rhs = self.term()?;
            value = self.calc.binary(&op_text, &value, &rhs)?;
        }
        Ok(value)
    }

    fn term(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.term_inner();
        self.frames -= 1;
        r
    }

    fn term_inner(&mut self) -> R<Value> {
        let mut value = self.unary()?;
        loop {
            let token = self.peek().clone();
            let explicit = match &token.kind {
                TokKind::Op(o) => matches!(o.as_str(), "*" | "/" | "//" | "%"),
                _ => false,
            };
            if explicit {
                let op = self.advance();
                let o = match &op.kind {
                    TokKind::Op(o) => o.clone(),
                    _ => unreachable!(),
                };
                let rhs = self.unary()?;
                value = self.calc.binary(&o, &value, &rhs)?;
                continue;
            }
            match &token.kind {
                TokKind::Number(_) => return msg("пропущен знак операции"),
                TokKind::Ident(_) | TokKind::LParen => {
                    let rhs = self.power()?;
                    value = self.calc.binary("*", &value, &rhs)?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn unary(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.unary_inner();
        self.frames -= 1;
        r
    }

    fn unary_inner(&mut self) -> R<Value> {
        if self.is_op(&["+", "-"]) {
            let token = self.advance();
            let is_minus = match &token.kind {
                TokKind::Op(o) => o == "-",
                _ => false,
            };
            let value = self.unary()?;
            if is_minus {
                return Ok(neg_value(&value));
            }
            return Ok(value);
        }
        self.power()
    }

    fn power(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.power_inner();
        self.frames -= 1;
        r
    }

    fn power_inner(&mut self) -> R<Value> {
        let base = self.postfix()?;
        if self.is_op(&["^", "**"]) {
            let token = self.advance();
            let exponent = self.unary()?;
            let _ = token;
            return self.calc.binary("^", &base, &exponent);
        }
        Ok(base)
    }

    fn postfix(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.postfix_inner();
        self.frames -= 1;
        r
    }

    fn postfix_inner(&mut self) -> R<Value> {
        let mut value = self.primary()?;
        while self.is_op(&["!"]) {
            self.advance();
            value = self.calc.factorial(&value)?;
        }
        Ok(value)
    }

    fn primary(&mut self) -> R<Value> {
        self.enter()?;
        let r = self.primary_inner();
        self.frames -= 1;
        r
    }

    fn primary_inner(&mut self) -> R<Value> {
        let token = self.peek().clone();
        match &token.kind {
            TokKind::Number(v) => {
                self.advance();
                Ok(v.clone())
            }
            TokKind::Ident(name) => {
                let name = name.clone();
                self.advance();
                if matches!(self.peek().kind, TokKind::LParen) {
                    self.advance();
                    let mut args: Vec<Value> = Vec::new();
                    if matches!(self.peek().kind, TokKind::RParen) {
                        self.advance();
                    } else {
                        loop {
                            args.push(self.expr()?);
                            if matches!(self.peek().kind, TokKind::Comma) {
                                self.advance();
                                continue;
                            }
                            if matches!(self.peek().kind, TokKind::RParen) {
                                self.advance();
                                break;
                            }
                            return msg("ожидалась запятая или закрывающая скобка");
                        }
                    }
                    return self.calc.call(&name, &args);
                }
                self.calc.lookup(&name)
            }
            TokKind::LParen => {
                self.advance();
                let value = self.expr()?;
                if !matches!(self.peek().kind, TokKind::RParen) {
                    return msg("ожидалась закрывающая скобка");
                }
                self.advance();
                Ok(value)
            }
            TokKind::End => msg("неожиданный конец выражения"),
            TokKind::Op(o) => msg(format!("неожиданный оператор «{}»", o)),
            _ => msg(format!("неожиданный элемент «{}»", token.display())),
        }
    }
}
const FUNCTION_NAMES: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "sqrt", "cbrt", "abs", "exp", "pow", "hypot", "ln", "log", "log2", "log10",
    "floor", "ceil", "round", "min", "max", "sign", "fact", "factorial", "degrees", "radians",
];

pub struct Calculator {
    pub angle_mode: AngleMode,
    pub ans: Value,
}

impl Calculator {
    pub fn new() -> Self {
        Calculator { angle_mode: AngleMode::Rad, ans: Value::Int(BigInt::zero()) }
    }

    pub fn evaluate(&mut self, text: &str) -> Result<Value, String> {
        let tokens = tokenize(text)?;
        let mut parser = Parser::new(tokens, self);
        match parser.parse() {
            Ok(v) => Ok(v),
            Err(CalcErr::Msg(m)) => Err(m),
            Err(CalcErr::Domain) => Err("аргумент вне области определения".to_string()),
            Err(CalcErr::ZeroDiv) => Err("деление на ноль".to_string()),
            Err(CalcErr::Overflow) => Err("слишком большое число".to_string()),
        }
    }

    fn lookup(&self, name: &str) -> R<Value> {
        if name == "ans" {
            return Ok(self.ans.clone());
        }
        match name {
            "pi" => return Ok(Value::Float(std::f64::consts::PI)),
            "e" => return Ok(Value::Float(std::f64::consts::E)),
            "tau" => return Ok(Value::Float(std::f64::consts::TAU)),
            _ => {}
        }
        if FUNCTION_NAMES.contains(&name) {
            msg(format!("для функции {}() нужны скобки, например {}(0)", name, name))
        } else {
            msg(format!("неизвестное имя «{}»", name))
        }
    }

    fn call(&self, name: &str, args: &[Value]) -> R<Value> {
        if !FUNCTION_NAMES.contains(&name) {
            return msg(format!("неизвестная функция «{}»", name));
        }
        let valid = match name {
            "atan2" | "pow" => args.len() == 2,
            "log" | "ln" | "round" => args.len() == 1 || args.len() == 2,
            "fact" | "factorial" => args.len() == 1 || args.len() == 2,
            "min" | "max" | "hypot" => true,
            _ => args.len() == 1,
        };
        if !valid {
            return msg(format!("неверное число аргументов для функции {}()", name));
        }
        let value = self.invoke(name, args).map_err(|e| match e {
            CalcErr::Domain => CalcErr::Msg(format!("{}(): аргумент вне области определения", name)),
            other => other,
        })?;
        finite(value)
    }

    fn clean(&self, result: f64) -> f64 {
        if result.abs() < 1e-12 {
            0.0
        } else if self.angle_mode == AngleMode::Deg {
            py_format_g(result, 12).parse::<f64>().unwrap_or(result)
        } else {
            result
        }
    }

    fn to_radians(&self, x: f64) -> f64 {
        if self.angle_mode == AngleMode::Deg {
            x * (std::f64::consts::PI / 180.0)
        } else {
            x
        }
    }

    fn from_radians(&self, rad: f64) -> R<Value> {
        if self.angle_mode == AngleMode::Deg {
            let result = rad * (180.0 / std::f64::consts::PI);
            if result.abs() < 1e-12 {
                return Ok(Value::Float(0.0));
            }
            let rounded = py_format_g(result, 12).parse::<f64>().unwrap_or(result);
            Ok(Value::Float(rounded))
        } else {
            Ok(Value::Float(rad))
        }
    }

    fn log_value(&self, arg: &Value, kind: LogKind) -> R<f64> {
        match arg {
            Value::Int(n) => {
                if *n <= BigInt::zero() {
                    Err(CalcErr::Domain)
                } else {
                    log_bigint(n, kind)
                }
            }
            Value::Float(f) => {
                if !(*f > 0.0) {
                    Err(CalcErr::Domain)
                } else {
                    Ok(log_func(kind, *f))
                }
            }
        }
    }

    fn invoke(&self, name: &str, args: &[Value]) -> R<Value> {
        match name {
            "sin" => {
                let x = args[0].to_f64()?;
                let r = u_sin(self.to_radians(x));
                Ok(Value::Float(self.clean(r)))
            }
            "cos" => {
                let x = args[0].to_f64()?;
                let r = u_cos(self.to_radians(x));
                Ok(Value::Float(self.clean(r)))
            }
            "tan" => {
                if self.angle_mode == AngleMode::Deg {
                    match &args[0] {
                        Value::Int(n) => {
                            let r = (n - BigInt::from(90)).mod_floor(&BigInt::from(180));
                            if r.is_zero() {
                                return msg("тангенс не определён при этом угле");
                            }
                        }
                        Value::Float(f) => {
                            if py_float_rem(*f - 90.0, 180.0).abs() < 1e-9 {
                                return msg("тангенс не определён при этом угле");
                            }
                        }
                    }
                }
                let x = args[0].to_f64()?;
                let r = u_tan(self.to_radians(x));
                Ok(Value::Float(self.clean(r)))
            }
            "asin" | "acos" => {
                let x = args[0].to_f64()?;
                let r = if name == "asin" { u_asin(x) } else { u_acos(x) };
                if r.is_nan() {
                    return Err(CalcErr::Domain);
                }
                self.from_radians(r)
            }
            "atan" => {
                let x = args[0].to_f64()?;
                self.from_radians(u_atan(x))
            }
            "atan2" => {
                let y = args[0].to_f64()?;
                let x = args[1].to_f64()?;
                self.from_radians(u_atan2(y, x))
            }
            "sinh" | "cosh" | "tanh" => {
                let x = args[0].to_f64()?;
                let r = match name {
                    "sinh" => u_sinh(x),
                    "cosh" => u_cosh(x),
                    _ => u_tanh(x),
                };
                Ok(Value::Float(r))
            }
            "sqrt" => {
                let x = args[0].to_f64()?;
                if x < 0.0 {
                    return Err(CalcErr::Domain);
                }
                Ok(Value::Float(x.sqrt()))
            }
            "cbrt" => {
                let x = args[0].to_f64()?;
                Ok(Value::Float(u_cbrt(x)))
            }
            "abs" => match &args[0] {
                Value::Int(n) => Ok(Value::Int(n.abs())),
                Value::Float(f) => Ok(Value::Float(f.abs())),
            },
            "exp" => {
                let x = args[0].to_f64()?;
                Ok(Value::Float(u_exp(x)))
            }
            "pow" => self.power(&args[0], &args[1]),
            "hypot" => {
                let mut vec: Vec<f64> = Vec::with_capacity(args.len());
                let mut max = 0.0_f64;
                for a in args {
                    let x = a.to_f64()?.abs();
                    if x > max {
                        max = x;
                    }
                    vec.push(x);
                }
                Ok(Value::Float(vector_norm(vec, max)))
            }
            "ln" => {
                let num = self.log_value(&args[0], LogKind::Ln)?;
                let den = match args.get(1) {
                    Some(v) => self.log_value(v, LogKind::Ln)?,
                    None => 1.0,
                };
                if den == 0.0 {
                    return Err(CalcErr::ZeroDiv);
                }
                Ok(Value::Float(num / den))
            }
            "log2" => Ok(Value::Float(self.log_value(&args[0], LogKind::Log2)?)),
            "log10" => Ok(Value::Float(self.log_value(&args[0], LogKind::Log10)?)),
            "log" => {
                let num = self.log_value(&args[0], LogKind::Ln)?;
                let den = match args.get(1) {
                    Some(v) => self.log_value(v, LogKind::Ln)?,
                    None => (10.0_f64).ln(),
                };
                if den == 0.0 {
                    return Err(CalcErr::ZeroDiv);
                }
                Ok(Value::Float(num / den))
            }
            "floor" => match &args[0] {
                Value::Int(n) => Ok(Value::Int(n.clone())),
                Value::Float(f) => {
                    let mut t = float_to_bigint_trunc(*f);
                    if *f < 0.0 && f.fract() != 0.0 {
                        t -= 1;
                    }
                    Ok(Value::Int(t))
                }
            },
            "ceil" => match &args[0] {
                Value::Int(n) => Ok(Value::Int(n.clone())),
                Value::Float(f) => {
                    let mut t = float_to_bigint_trunc(*f);
                    if *f > 0.0 && f.fract() != 0.0 {
                        t += 1;
                    }
                    Ok(Value::Int(t))
                }
            },
            "round" => {
                let default = Value::Int(BigInt::zero());
                let nd = args.get(1).unwrap_or(&default);
                calc_round_impl(&args[0], nd)
            }
            "min" | "max" => {
                if args.is_empty() {
                    return if name == "min" {
                        msg("min() требует хотя бы один аргумент")
                    } else {
                        msg("max() требует хотя бы один аргумент")
                    };
                }
                let want_less = name == "min";
                let mut best = &args[0];
                for item in &args[1..] {
                    let ord = compare_values(item, best);
                    if (want_less && ord == Ordering::Less) || (!want_less && ord == Ordering::Greater) {
                        best = item;
                    }
                }
                Ok(best.clone())
            }
            "sign" => {
                let n: i64 = match &args[0] {
                    Value::Int(n) => {
                        if *n > BigInt::zero() {
                            1
                        } else if *n < BigInt::zero() {
                            -1
                        } else {
                            0
                        }
                    }
                    Value::Float(f) => {
                        if *f > 0.0 {
                            1
                        } else if *f < 0.0 {
                            -1
                        } else {
                            0
                        }
                    }
                };
                Ok(Value::Int(BigInt::from(n)))
            }
            "fact" | "factorial" => match args.first() {
                Some(v) => self.factorial(v),
                None => msg(format!("неверное число аргументов для функции {}()", name)),
            },
            "degrees" => {
                let x = args[0].to_f64()?;
                Ok(Value::Float(x * (180.0 / std::f64::consts::PI)))
            }
            "radians" => {
                let x = args[0].to_f64()?;
                Ok(Value::Float(x * (std::f64::consts::PI / 180.0)))
            }
            _ => msg(format!("неизвестная функция «{}»", name)),
        }
    }

    fn binary(&self, op: &str, left: &Value, right: &Value) -> R<Value> {
        match op {
            "+" => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                _ => {
                    let a = left.to_f64()?;
                    let b = right.to_f64()?;
                    finite(Value::Float(a + b))
                }
            },
            "-" => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                _ => {
                    let a = left.to_f64()?;
                    let b = right.to_f64()?;
                    finite(Value::Float(a - b))
                }
            },
            "*" => match (left, right) {
                (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                _ => {
                    let a = left.to_f64()?;
                    let b = right.to_f64()?;
                    finite(Value::Float(a * b))
                }
            },
            "/" => {
                if is_zero(right) {
                    return Err(CalcErr::ZeroDiv);
                }
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Float(ratio_to_f64(a, b)?)),
                    _ => {
                        let a = left.to_f64()?;
                        let b = right.to_f64()?;
                        finite(Value::Float(a / b))
                    }
                }
            }
            "//" => {
                if is_zero(right) {
                    return Err(CalcErr::ZeroDiv);
                }
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.div_floor(b))),
                    _ => {
                        let a = left.to_f64()?;
                        let b = right.to_f64()?;
                        let (q, _) = py_float_divmod(a, b);
                        finite(Value::Float(q))
                    }
                }
            }
            "%" => {
                if is_zero(right) {
                    return Err(CalcErr::ZeroDiv);
                }
                match (left, right) {
                    (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.mod_floor(b))),
                    _ => {
                        let a = left.to_f64()?;
                        let b = right.to_f64()?;
                        finite(Value::Float(py_float_rem(a, b)))
                    }
                }
            }
            "^" => {
                let r = self.power(left, right)?;
                finite(r)
            }
            _ => msg(format!("неизвестная операция «{}»", op)),
        }
    }

    fn factorial(&self, value: &Value) -> R<Value> {
        let n: BigInt = match value {
            Value::Float(f) => {
                if !f.is_finite() || f.fract() != 0.0 {
                    return msg("факториал определён только для целых неотрицательных чисел");
                }
                float_to_bigint_trunc(*f)
            }
            Value::Int(n) => n.clone(),
        };
        if n.sign() == Sign::Minus {
            return msg("факториал определён только для целых неотрицательных чисел");
        }
        if n > BigInt::from(MAX_FACTORIAL) {
            return msg(format!("слишком большое число для факториала (максимум {})", MAX_FACTORIAL));
        }
        let k = n.to_u32().unwrap();
        let mut result = BigInt::one();
        for i in 2..=k {
            result *= i;
        }
        Ok(Value::Int(result))
    }

    fn power(&self, base: &Value, exponent: &Value) -> R<Value> {
        if let (Value::Int(b), Value::Int(e)) = (base, exponent) {
            if e.is_zero() {
                return Ok(Value::Int(BigInt::one()));
            }
            if e.sign() == Sign::Plus {
                if b.is_zero() {
                    return Ok(Value::Int(BigInt::zero()));
                }
                if *b == BigInt::one() {
                    return Ok(Value::Int(BigInt::one()));
                }
                if *b == BigInt::from(-1) {
                    return Ok(Value::Int(if e.is_odd() { BigInt::from(-1) } else { BigInt::one() }));
                }
                // |base| > 1, exponent > 0
                let exp_f = int_to_f64(e)?;
                let lg = log_bigint(&b.abs(), LogKind::Log10)?;
                if exp_f * lg > MAX_INT_POWER_DIGITS {
                    return msg("слишком большое число");
                }
                let eu = e.to_u32().unwrap();
                return Ok(Value::Int(b.pow(eu)));
            }
        }
        let iv = base.to_f64()?;
        let iw = exponent.to_f64()?;
        Ok(Value::Float(float_pow(iv, iw)?))
    }
}

/// Python's float_pow (Objects/floatobject.c), using the system UCRT pow().
fn float_pow(mut iv: f64, iw: f64) -> R<f64> {
    if iw == 0.0 {
        return Ok(1.0);
    }
    if iv.is_nan() {
        return Ok(iv);
    }
    if iw.is_nan() {
        return Ok(if iv == 1.0 { 1.0 } else { iw });
    }
    if iw.is_infinite() {
        let a = iv.abs();
        if a == 1.0 {
            return Ok(1.0);
        }
        if (iw > 0.0) == (a > 1.0) {
            return Ok(iw.abs());
        }
        return Ok(0.0);
    }
    if iv.is_infinite() {
        let odd = u_fmod(iw.abs(), 2.0) == 1.0;
        if iw > 0.0 {
            return Ok(if odd { iv } else { iv.abs() });
        }
        return Ok(if odd { 0.0_f64.copysign(iv) } else { 0.0 });
    }
    if iv == 0.0 {
        let odd = u_fmod(iw.abs(), 2.0) == 1.0;
        if iw < 0.0 {
            return Err(CalcErr::ZeroDiv);
        }
        return Ok(if odd { iv } else { 0.0 });
    }
    let mut negate_result = false;
    if iv < 0.0 {
        if iw != iw.floor() {
            if u_pow(-iv, iw).is_infinite() {
                return Err(CalcErr::Overflow);
            }
            return msg("результат не является действительным числом (корень из отрицательного числа)");
        }
        iv = -iv;
        negate_result = u_fmod(iw.abs(), 2.0) == 1.0;
    }
    if iv == 1.0 {
        return Ok(if negate_result { -1.0 } else { 1.0 });
    }
    let mut ix = u_pow(iv, iw);
    if !ix.is_finite() {
        return Err(CalcErr::Overflow);
    }
    if negate_result {
        ix = -ix;
    }
    Ok(ix)
}