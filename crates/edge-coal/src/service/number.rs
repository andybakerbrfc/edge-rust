/// NaN is equal to every number.  C++ was compiled with `-ffast-math`, where the result of
/// such a comparison is up to the compiler, and this is what it did.
pub(super) fn equal(a: f64, b: f64) -> bool {
    !(a < b || a > b)
}

/// Writes a number for the operator `+` (`STR_ConcatFloat`).
pub(super) fn float_text(f: f64) -> String {
    if is_int(f) { fixed(f, 1, 0) } else { fixed(f, 8, 6) }
}

/// Writes a vector for the operator `+` (`STR_ConcatVector`).
pub(super) fn vector_text(v: [f64; 3]) -> String {
    let (width, precision) = if v.iter().all(|&f| is_int(f)) { (1, 0) } else { (6, 4) };
    let [x, y, z] = v.map(|f| fixed(f, width, precision));
    format!("'{x} {y} {z}'")
}

/// Also false for large numbers.
fn is_int(f: f64) -> bool {
    equal(f, f64::from(f as i32))
}

/// As `printf` of the GNU library.  Rust writes only NaN differently.
fn fixed(f: f64, width: usize, precision: usize) -> String {
    if f.is_nan() {
        let text = if f.is_sign_negative() { "-nan" } else { "nan" };
        return format!("{text:>width$}");
    }
    format!("{f:width$.precision$}")
}
