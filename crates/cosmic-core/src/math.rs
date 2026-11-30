//! Pure-stdlib numerical, statistical, signal-processing (Radix-2 FFT), and JSON utilities.
//! Zero external crate dependencies — compiles identically on native CPUs and `wasm32-unknown-unknown`.

use std::f64::consts::PI;
use std::ops::{Add, Div, Mul, Sub};

/// High-quality 256-bit PRNG (`xoshiro256**`) seeded via `SplitMix64`.
#[derive(Debug, Clone)]
pub struct Rng {
    s: [u64; 4],
    spare_normal: Option<f64>,
}

impl Rng {
    pub fn from_seed(seed: u64) -> Self {
        let mut z = if seed == 0 { 0x9e3779b97f4a7c15 } else { seed };
        let mut next_sm = || {
            z = z.wrapping_add(0x9e3779b97f4a7c15);
            let mut y = z;
            y = (y ^ (y >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            y = (y ^ (y >> 27)).wrapping_mul(0x94d049bb133111eb);
            y ^ (y >> 31)
        };
        Self {
            s: [next_sm(), next_sm(), next_sm(), next_sm()],
            spare_normal: None,
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Uniform float in [0.0, 1.0).
    #[inline]
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }

    /// Standard normal N(0, 1) via Box-Muller transform.
    pub fn next_normal(&mut self) -> f64 {
        if let Some(v) = self.spare_normal.take() {
            return v;
        }
        let u1 = self.next_f64().max(1e-15);
        let u2 = self.next_f64();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = 2.0 * PI * u2;
        self.spare_normal = Some(r * theta.sin());
        r * theta.cos()
    }

    /// Uniform unit vector on the 2-sphere S^2.
    pub fn next_unit_vec3(&mut self) -> [f64; 3] {
        let z = 2.0 * self.next_f64() - 1.0;
        let phi = 2.0 * PI * self.next_f64();
        let r = (1.0 - z * z).max(0.0).sqrt();
        [r * phi.cos(), r * phi.sin(), z]
    }
}

/// Complex double-precision scalar.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    #[inline]
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    #[inline]
    pub fn exp_i(theta: f64) -> Self {
        Self {
            re: theta.cos(),
            im: theta.sin(),
        }
    }

    #[inline]
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline]
    pub fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    #[inline]
    pub fn abs(self) -> f64 {
        self.norm_sq().sqrt()
    }
}

impl Add for Complex {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl Sub for Complex {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl Div<f64> for Complex {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f64) -> Self {
        Self::new(self.re / rhs, self.im / rhs)
    }
}

/// In-place iterative Radix-2 Cooley-Tukey FFT.
/// `buf.len()` must be a power of 2.
pub fn fft_radix2(buf: &mut [Complex], inverse: bool) {
    let n = buf.len();
    assert!(n.is_power_of_two(), "FFT length must be a power of two");
    if n <= 1 {
        return;
    }

    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let ang = sign * 2.0 * PI / (len as f64);
        let wlen = Complex::exp_i(ang);
        let half = len >> 1;
        for i in (0..n).step_by(len) {
            let mut w = Complex::new(1.0, 0.0);
            for k in 0..half {
                let u = buf[i + k];
                let v = buf[i + k + half] * w;
                buf[i + k] = u + v;
                buf[i + k + half] = u - v;
                w = w * wlen;
            }
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / (n as f64);
        for c in buf.iter_mut() {
            c.re *= inv_n;
            c.im *= inv_n;
        }
    }
}

/// Composite Simpson's rule numerical integration on `[a, b]` with `n` (even) subintervals.
pub fn simpson_integrate<F: Fn(f64) -> f64>(f: F, a: f64, b: f64, n: usize) -> f64 {
    let steps = (n.max(2) + 1) & !1; // force even >= 2
    let h = (b - a) / (steps as f64);
    let mut sum = f(a) + f(b);
    for i in 1..steps {
        let x = a + (i as f64) * h;
        sum += if i % 2 == 0 { 2.0 } else { 4.0 } * f(x);
    }
    sum * h / 3.0
}

/// Complementary error function erfc(x) (Abramowitz & Stegun 7.1.26, max abs error < 1.5e-7).
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = -z * z - 1.26551223
        + t * (1.00002368
            + t * (0.37409196
                + t * (0.09678418
                    + t * (-0.18628806
                        + t * (0.27886807
                            + t * (-1.13520398
                                + t * (1.48851587
                                    + t * (-0.82215223 + t * 0.17087277))))))));
    let ans = t * poly.exp();
    if x >= 0.0 { ans } else { 2.0 - ans }
}

/// Two-sided normal p-value for z-score `z`.
pub fn normal_two_sided_p(z: f64) -> f64 {
    erfc(z.abs() / std::f64::consts::SQRT_2).clamp(0.0, 1.0)
}

/// Upper-tail normal p-value P(Z >= z).
pub fn normal_upper_p(z: f64) -> f64 {
    (0.5 * erfc(z / std::f64::consts::SQRT_2)).clamp(0.0, 1.0)
}

/// Exact analytical upper-tail survival probability P(Chi^2_3 >= x) for 3 degrees of freedom:
/// P(Chi^2_3 >= x) = erfc(sqrt(x / 2)) + sqrt(2 x / pi) * exp(-x / 2).
pub fn chi2_dof3_upper_p(x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let half_x = 0.5 * x;
    let term1 = erfc(half_x.sqrt());
    let term2 = (2.0 * x / PI).sqrt() * (-half_x).exp();
    (term1 + term2).clamp(0.0, 1.0)
}

/// Inverse two-sided standard normal Z >= 0 from two-sided p-value `p = erfc(Z / sqrt(2))`.
/// Uses 54-step monotonic bisection on `[0.0, 38.5]`, guaranteeing unconditional convergence
/// without derivative underflow or tail overshoot.
pub fn normal_two_sided_z_from_p(p: f64) -> f64 {
    let pc = p.clamp(1e-300, 1.0);
    if pc >= 1.0 {
        return 0.0;
    }
    let mut lo = 0.0_f64;
    let mut hi = 38.5_f64;
    for _ in 0..54 {
        let mid = 0.5 * (lo + hi);
        if erfc(mid / std::f64::consts::SQRT_2) > pc {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Converts a 3-DOF Delta-Chi^2 improvement (e.g., 3D spatial dipole dx, dy, dz) into its exact
/// two-sided Gaussian-equivalent sigma significance under Wilks' theorem.
pub fn chi2_dof3_equiv_sigma(delta_chi2: f64) -> f64 {
    if delta_chi2 <= 0.0 {
        return 0.0;
    }
    normal_two_sided_z_from_p(chi2_dof3_upper_p(delta_chi2))
}

/// Formats an `f64` safely for JSON (mapping non-finite values to `0.0`).
pub fn json_f64(v: f64) -> String {
    if v.is_finite() {
        format!("{:.6}", v)
    } else {
        "0.0".to_string()
    }
}

/// Formats an `f64` in scientific/precise form safely for JSON.
pub fn json_f64_sci(v: f64) -> String {
    if v.is_finite() {
        format!("{:.6e}", v)
    } else {
        "0.0".to_string()
    }
}

/// Escapes a Rust string into a valid JSON string literal (including quotes).
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_roundtrip_and_single_tone_peak() {
        let n = 64;
        let mut sig: Vec<Complex> = (0..n)
            .map(|k| Complex::new((2.0 * PI * 7.0 * (k as f64) / (n as f64)).cos(), 0.0))
            .collect();
        let orig = sig.clone();
        fft_radix2(&mut sig, false);
        assert!(sig[7].abs() > 31.9);
        assert!(sig[n - 7].abs() > 31.9);
        assert!(sig[3].abs() < 1e-10);

        fft_radix2(&mut sig, true);
        for (a, b) in sig.iter().zip(orig.iter()) {
            assert!((a.re - b.re).abs() < 1e-10);
            assert!((a.im - b.im).abs() < 1e-10);
        }
    }

    #[test]
    fn simpson_integrates_polynomial_exactly() {
        let val = simpson_integrate(|x| x * x * x, 0.0, 2.0, 16);
        assert!((val - 4.0).abs() < 1e-12);
    }

    #[test]
    fn normal_tail_values_match_standard_table() {
        assert!((normal_two_sided_p(0.0) - 1.0).abs() < 1e-6);
        assert!((normal_two_sided_p(1.959964) - 0.05).abs() < 1e-4);
        assert!(normal_two_sided_p(5.0) < 1e-6);
    }
}
