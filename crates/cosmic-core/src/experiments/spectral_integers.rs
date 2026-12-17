//! Experimental, speculative toy: "spectral integers".
//!
//! Source (UNVERIFIED social-media claim, not a paper and not evidence):
//! an X post by @app0zai,
//! <https://x.com/app0zai/status/2132949789365166278>,
//! which describes a supposed OpenAI result called "Arithmetic Tensor Geometry"
//! extended to a spectral framework for the integers. This crate does not
//! treat that claim as established. Nothing here is fed into the Bayesian
//! P(Simulation) waterfall.
//!
//! What *is* implemented, and is mathematically well-defined:
//!
//! 1. **Integer as a spectral signal.** Each prime power \(p^a\) in \(n\) is a
//!    tone at vertical frequency \(r = \ln p\), with thermal amplitude
//!    \(a\, p^{-h}\) at temperature \(h \ge 0\). The unit \(1\) (and every
//!    \(n \ge 1\)) also carries a zero-frequency tone of amplitude 1.
//!    A radix-2 FFT (from `math::fft_radix2`) turns that sum of complex
//!    exponentials into a power spectrum a frequency window can read.
//!
//! 2. **Fermat folding.** For a modulus \(q \ge 2\), the map
//!    \(r \mapsto r \bmod \ln q\) wraps the frequency axis onto a circle of
//!    period \(\ln q\). In base \(q\), the digit at place \(k\) sits at
//!    \(r_k = k \ln q\), so one full period of that axis contains exactly one
//!    digit. Separately, for prime \(q\), Fermat's little theorem says
//!    \(x^q \equiv x \pmod q\). That congruence is *checked*, not assumed:
//!    it also holds for some composites (Carmichael numbers such as 561),
//!    so it is not used as a primality test.
//!
//! 3. **Bose–Einstein vs Fermi–Dirac tails.** The damped tower
//!    \(\sum_{i=1}^{\infty} e^{-i z} = 1/(e^z - 1)\) for \(z > 0\) is the
//!    bosonic mean occupation (unlimited copies). A single exterior slot,
//!    empty or occupied, has mean \(1/(e^z + 1)\).
//!
//! 4. **Arithmetic derivative.** The standard Barbeau derivative:
//!    \(p' = 1\) for a prime, Leibniz \((uv)' = u'v + uv'\), hence the power
//!    rule \((p^m)' = m p^{m-1}\). For \(p^2\), \((p^2)' = 2p\) is still
//!    divisible by \(p\) (a second layer). For \(n > 1\), \(p \mid n'\) if and
//!    only if \(p^2 \mid n\), so the lit primes separate squarefree,
//!    powerful, and mixed integers.
//!
//! 5. **Order-1 window product.**
//!    \((z_1 + \xi y_1)(z_2 + \xi y_2) = z_1 z_2 + \xi(z_1 y_2 + y_1 z_2) + \xi^2 y_1 y_2\).
//!    The coefficient of \(\xi\) is Leibniz's rule, so the jet carries a
//!    value together with its arithmetic derivative. Dropping \(\xi^2\) is
//!    the dual-number truncation; the retained \(\xi^2\) term is reported
//!    alongside it. A finite scan for three consecutive powerful numbers is
//!    an Erdős–Mollin–Walsh *check*, not a proof (the conjecture is open).

use crate::math::{fft_radix2, json_f64, json_str, Complex};

/// Canonical source post. The claim in that post is unverified.
pub const SOURCE_URL: &str = "https://x.com/app0zai/status/2132949789365166278";

/// Machine-readable status. This module is not a measurement.
pub const STATUS: &str = "experimental-speculative";

/// Vertical-frequency span that the FFT treats as Nyquist.
/// \(\ln 256 = 8 \ln 2\), so the tone of the prime 2 lands on an integer bin.
pub fn nyquist_vertical_frequency() -> f64 {
    256.0_f64.ln()
}

/// Prime factorization of `n` as `(prime, exponent)` pairs, ascending.
/// `n <= 1` has an empty factorization (the empty product is 1).
pub fn factorize(n: u64) -> Vec<(u64, u32)> {
    let mut factors = Vec::new();
    if n <= 1 {
        return factors;
    }
    let mut x = n;
    let push = |x: &mut u64, p: u64, out: &mut Vec<(u64, u32)>| {
        if !(*x).is_multiple_of(p) {
            return;
        }
        let mut exp = 0u32;
        while (*x).is_multiple_of(p) {
            *x /= p;
            exp += 1;
        }
        out.push((p, exp));
    };
    push(&mut x, 2, &mut factors);
    let mut p = 3u64;
    while p <= x / p {
        push(&mut x, p, &mut factors);
        p += 2;
    }
    if x > 1 {
        factors.push((x, 1));
    }
    factors
}

/// Trial-division primality. `factorize` is the source of truth.
pub fn is_prime(n: u64) -> bool {
    match factorize(n).as_slice() {
        [(p, 1)] => *p == n,
        _ => false,
    }
}

/// Modular power `base^exp mod modulus`. `modulus <= 1` yields 0.
pub fn pow_mod(base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus <= 1 {
        return 0;
    }
    let m = u128::from(modulus);
    let mut acc = 1u128;
    let mut b = u128::from(base) % m;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = (acc * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    acc as u64
}

/// Arithmetic class of a positive integer under the derivative layer test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticClass {
    /// The integer 0. The derivative is defined as 0 by continuity of the rules.
    Zero,
    /// The integer 1: both squarefree and powerful, by the empty-product conventions.
    Unit,
    /// `n > 1` and every exponent is 1. Equivalent to `gcd(n, n') = 1`.
    Squarefree,
    /// `n > 1` and every exponent is at least 2 (squareful / powerful).
    Powerful,
    /// `n > 1` with at least one exponent `>= 2` and at least one exponent `= 1`.
    Mixed,
}

impl ArithmeticClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::Unit => "unit",
            Self::Squarefree => "squarefree",
            Self::Powerful => "powerful",
            Self::Mixed => "mixed",
        }
    }
}

/// `n` is squarefree when it is not divisible by any square `p^2`.
/// `0` is not squarefree. `1` is squarefree.
pub fn is_squarefree(n: u64) -> bool {
    n >= 1 && factorize(n).iter().all(|&(_, e)| e <= 1)
}

/// `n` is powerful (squareful) when every prime factor satisfies `p^2 | n`.
/// `1` is powerful (there is no prime factor to fail the test). `0` is not.
pub fn is_powerful(n: u64) -> bool {
    n >= 1 && factorize(n).iter().all(|&(_, e)| e >= 2)
}

pub fn arithmetic_class(n: u64) -> ArithmeticClass {
    if n == 0 {
        ArithmeticClass::Zero
    } else if n == 1 {
        ArithmeticClass::Unit
    } else if is_squarefree(n) {
        ArithmeticClass::Squarefree
    } else if is_powerful(n) {
        ArithmeticClass::Powerful
    } else {
        ArithmeticClass::Mixed
    }
}

/// Arithmetic derivative `n'` on the non-negative integers.
///
/// `0' = 0`, `1' = 0`, `p' = 1` for prime `p`, and
/// `(p^m)' = m p^{m-1}`. The value fits in `u128` for every `u64` input:
/// each term is `a * n / p` with `a <= 63`.
pub fn arithmetic_derivative(n: u64) -> u128 {
    if n <= 1 {
        return 0;
    }
    let n128 = u128::from(n);
    factorize(n)
        .into_iter()
        .map(|(p, e)| u128::from(e) * (n128 / u128::from(p)))
        .sum()
}

/// Power rule as a direct formula: `(p^m)' = m p^{m-1}`, and `p' = 1`.
pub fn prime_power_derivative(prime: u64, exponent: u32) -> u128 {
    if prime <= 1 || exponent == 0 {
        return 0;
    }
    if exponent == 1 {
        return 1;
    }
    let mut acc = u128::from(exponent);
    for _ in 0..(exponent - 1) {
        acc = acc.saturating_mul(u128::from(prime));
    }
    acc
}

fn valuation(mut x: u128, prime: u64) -> u32 {
    if prime <= 1 {
        return 0;
    }
    let p = u128::from(prime);
    let mut v = 0u32;
    while x >= p && x.is_multiple_of(p) {
        x /= p;
        v += 1;
    }
    v
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// One prime's contribution to the derivative layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrimeLayer {
    pub prime: u64,
    pub exponent: u32,
    /// `v_p(n')`. This is at least 1 exactly when `exponent >= 2`.
    pub derivative_valuation: u32,
    pub layer_lit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivativeReport {
    pub n: u64,
    pub derivative: u128,
    pub class: ArithmeticClass,
    pub squarefree: bool,
    pub powerful: bool,
    /// Primes `p | n` for which `p | n'` — the second layer is lit.
    pub lit_primes: Vec<u64>,
    pub max_layer: u32,
    /// `gcd(n, n')`. For `n > 0` this is 1 exactly when `n` is squarefree.
    pub gcd_with_n: u128,
    pub layers: Vec<PrimeLayer>,
}

pub fn analyze_derivative(n: u64) -> DerivativeReport {
    let derivative = arithmetic_derivative(n);
    let class = arithmetic_class(n);
    let mut layers = Vec::new();
    for (prime, exponent) in factorize(n) {
        let derivative_valuation = valuation(derivative, prime);
        layers.push(PrimeLayer {
            prime,
            exponent,
            derivative_valuation,
            layer_lit: derivative_valuation >= 1,
        });
    }
    let lit_primes = layers
        .iter()
        .filter(|layer| layer.layer_lit)
        .map(|layer| layer.prime)
        .collect();
    let max_layer = layers
        .iter()
        .map(|layer| layer.derivative_valuation)
        .max()
        .unwrap_or(0);
    DerivativeReport {
        n,
        derivative,
        class,
        squarefree: is_squarefree(n),
        powerful: is_powerful(n),
        lit_primes,
        max_layer,
        gcd_with_n: gcd_u128(u128::from(n), derivative),
        layers,
    }
}

/// An order-1 window: the value `z` and the coefficient `y` of `ξ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order1Window {
    pub value: u128,
    pub derivative: u128,
}

impl Order1Window {
    pub fn from_integer(n: u64) -> Self {
        Self {
            value: u128::from(n),
            derivative: arithmetic_derivative(n),
        }
    }
}

/// `(value, ξ coefficient, ξ² coefficient)` of a product of two order-1 windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JetProduct {
    pub value: u128,
    pub xi: u128,
    pub xi2: u128,
    pub overflow: bool,
}

/// `(z1 + ξ y1)(z2 + ξ y2) = z1 z2 + ξ (z1 y2 + y1 z2) + ξ² y1 y2`.
///
/// On overflow of any coefficient the fields are 0 and `overflow` is set.
/// Every product of two `u64` integers' windows fits in `u128`.
pub fn order1_product(left: Order1Window, right: Order1Window) -> JetProduct {
    let value = left.value.checked_mul(right.value);
    let xi = match (
        left.value.checked_mul(right.derivative),
        left.derivative.checked_mul(right.value),
    ) {
        (Some(a), Some(b)) => a.checked_add(b),
        _ => None,
    };
    let xi2 = left.derivative.checked_mul(right.derivative);
    match (value, xi, xi2) {
        (Some(value), Some(xi), Some(xi2)) => JetProduct {
            value,
            xi,
            xi2,
            overflow: false,
        },
        _ => JetProduct {
            value: 0,
            xi: 0,
            xi2: 0,
            overflow: true,
        },
    }
}

/// Split `n` into two order-1 windows and multiply them.
///
/// - prime power `p^m` with `m >= 2` splits as `p * p^{m-1}` (a simple prime
///   times a still-powerful cofactor), so the product's `ξ` term is divisible
///   by `p`;
/// - two or more distinct prime factors split as `p^a * (n / p^a)`;
/// - a simple prime splits as `p * 1`, and `ξ² = 0`;
/// - `0` and `1` are trivial windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwoWindowDemo {
    pub left_n: u64,
    pub right_n: u64,
    pub product: JetProduct,
    pub matches_derivative: bool,
    /// Some prime with exponent `>= 2` still divides the `ξ` coefficient.
    pub second_layer_lit: bool,
    pub class: ArithmeticClass,
}

pub fn two_window_demo(n: u64) -> TwoWindowDemo {
    let class = arithmetic_class(n);
    let (left_n, right_n) = split_windows(n);
    let product = order1_product(
        Order1Window::from_integer(left_n),
        Order1Window::from_integer(right_n),
    );
    let matches_derivative = !product.overflow
        && product.value == u128::from(n)
        && product.xi == arithmetic_derivative(n);
    let second_layer_lit = analyze_derivative(n)
        .layers
        .iter()
        .any(|layer| layer.layer_lit);
    TwoWindowDemo {
        left_n,
        right_n,
        product,
        matches_derivative,
        second_layer_lit,
        class,
    }
}

fn split_windows(n: u64) -> (u64, u64) {
    if n <= 1 {
        return (n, 1);
    }
    let factors = factorize(n);
    let (p, e) = factors[0];
    if factors.len() == 1 && e >= 2 {
        return (p, n / p);
    }
    let mut left = 1u64;
    for _ in 0..e {
        left = left.saturating_mul(p);
    }
    (left, n / left)
}

/// One thermally weighted prime tone.
#[derive(Debug, Clone, PartialEq)]
pub struct SpectralTone {
    pub prime: u64,
    pub exponent: u32,
    /// Vertical frequency `r = ln(prime)`, the coordinate the post calls the
    /// "vertical" momentum. This is a definition of the toy, not a measurement.
    pub vertical_frequency_r: f64,
    /// `exponent * prime^{-temperature}`. At `h = 0` this is just the exponent.
    pub thermal_amplitude: f64,
    /// FFT bin after folding into `0 .. bins/2`.
    pub fft_bin: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrequencyWindow {
    pub r_min: f64,
    pub r_max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IntegerSpectrum {
    pub n: u64,
    pub temperature_h: f64,
    pub bins: usize,
    pub nyquist_r: f64,
    /// Amplitude of the `r = 0` carrier. `1` for every `n >= 1`, else `0`.
    pub unit_amplitude: f64,
    pub tones: Vec<SpectralTone>,
    /// `|FFT[k]|^2 / N^2` for `k = 0 .. N/2`. A pure tone of amplitude `A`
    /// placed on an integer bin contributes exactly `A^2` to that bin.
    pub power: Vec<f64>,
    /// Vertical frequency represented by FFT bin `k` before aliasing.
    pub frequency_r: Vec<f64>,
}

fn fft_length(bins: usize) -> usize {
    let n = bins.clamp(16, 4096);
    let n = n.next_power_of_two();
    n.clamp(16, 4096)
}

fn bin_for_frequency(r: f64, bins: usize, nyquist_r: f64) -> usize {
    let half = bins / 2;
    if half == 0 || !(nyquist_r.is_finite() && nyquist_r > 0.0) || !r.is_finite() {
        return 0;
    }
    let scaled = (r / nyquist_r) * (half as f64);
    let k = scaled.round() as i64;
    k.rem_euclid(half as i64) as usize
}

/// Build the thermal prime-tone signal and its power spectrum.
///
/// `bins` is rounded up to a power of two and clamped to `16..=4096`.
/// Frequencies at or above Nyquist alias by `rem_euclid(bins/2)`, which is
/// the toy's stand-in for "reading through a finite frequency window".
pub fn integer_spectrum(n: u64, temperature_h: f64, bins: usize) -> IntegerSpectrum {
    let temperature_h = if temperature_h.is_finite() {
        temperature_h.max(0.0)
    } else {
        0.0
    };
    let bins = fft_length(bins);
    let nyquist_r = nyquist_vertical_frequency();
    let unit_amplitude = if n >= 1 { 1.0 } else { 0.0 };
    let mut tones = Vec::new();
    for (prime, exponent) in factorize(n) {
        let r = (prime as f64).ln();
        let thermal_amplitude = (exponent as f64) * (prime as f64).powf(-temperature_h);
        tones.push(SpectralTone {
            prime,
            exponent,
            vertical_frequency_r: r,
            thermal_amplitude,
            fft_bin: bin_for_frequency(r, bins, nyquist_r),
        });
    }

    let mut signal = vec![Complex::new(0.0, 0.0); bins];
    let n_f = bins as f64;
    for (t, sample) in signal.iter_mut().enumerate() {
        let mut acc = Complex::new(unit_amplitude, 0.0);
        for tone in &tones {
            let theta = 2.0 * std::f64::consts::PI * (tone.fft_bin as f64) * (t as f64) / n_f;
            let rotor = Complex::exp_i(theta);
            acc = acc
                + Complex::new(
                    rotor.re * tone.thermal_amplitude,
                    rotor.im * tone.thermal_amplitude,
                );
        }
        *sample = acc;
    }
    fft_radix2(&mut signal, false);
    let norm = n_f * n_f;
    let half = bins / 2;
    let power = (0..half).map(|k| signal[k].norm_sq() / norm).collect();
    let frequency_r = (0..half)
        .map(|k| (k as f64) / (half as f64) * nyquist_r)
        .collect();
    IntegerSpectrum {
        n,
        temperature_h,
        bins,
        nyquist_r,
        unit_amplitude,
        tones,
        power,
        frequency_r,
    }
}

/// Sum of thermal amplitudes whose vertical frequency lies in `[r_min, r_max)`.
pub fn window_thermal_mass(spec: &IntegerSpectrum, window: FrequencyWindow) -> f64 {
    spec.tones
        .iter()
        .filter(|tone| {
            tone.vertical_frequency_r >= window.r_min && tone.vertical_frequency_r < window.r_max
        })
        .map(|tone| tone.thermal_amplitude)
        .sum()
}

/// Sum of FFT power in bins whose center frequency lies in `[r_min, r_max)`.
pub fn window_power(spec: &IntegerSpectrum, window: FrequencyWindow) -> f64 {
    spec.power
        .iter()
        .zip(spec.frequency_r.iter())
        .filter(|(_, r)| **r >= window.r_min && **r < window.r_max)
        .map(|(power, _)| *power)
        .sum()
}

/// Period of the logarithmic circle: `ln q` for `q >= 2`.
pub fn log_circle_period(q: u64) -> Option<f64> {
    if q < 2 {
        None
    } else {
        Some((q as f64).ln())
    }
}

/// Fold `r` onto `[0, ln q)`. Identifies frequencies that differ by a factor of `q`.
pub fn fold_frequency(r: f64, q: u64) -> Option<f64> {
    let period = log_circle_period(q)?;
    if !r.is_finite() {
        return None;
    }
    let mut x = r % period;
    if x < 0.0 {
        x += period;
    }
    Some(x)
}

/// Angle, in radians, of `r` on the circle `R / (ln q) Z`.
pub fn log_circle_angle(r: f64, q: u64) -> Option<f64> {
    let period = log_circle_period(q)?;
    let folded = fold_frequency(r, q)?;
    Some(folded / period * std::f64::consts::TAU)
}

/// Base-`q` digits of `n`, least-significant digit first. `q >= 2`.
pub fn base_q_digits(n: u64, q: u64) -> Vec<u32> {
    if q < 2 {
        return Vec::new();
    }
    if n == 0 {
        return vec![0];
    }
    let mut x = n;
    let mut digits = Vec::new();
    while x > 0 {
        digits.push((x % q) as u32);
        x /= q;
    }
    digits
}

/// Recover the base-`q` digit at `place` by reading one period of the
/// unfolded axis: the window `[place * ln q, (place + 1) * ln q)`.
///
/// Higher places that are past the last nonzero digit read as 0.
/// Returns `None` when `q < 2`.
pub fn residue_digit_from_window(n: u64, q: u64, place: u32) -> Option<u32> {
    let period = log_circle_period(q)?;
    let start = f64::from(place) * period;
    let mut found = 0u32;
    for (k, digit) in base_q_digits(n, q).into_iter().enumerate() {
        let r = (k as f64) * period;
        if r >= start && r < start + period {
            found = digit;
        }
    }
    Some(found)
}

/// `Some(true/false)` when every residue `x in 0..q` was checked for
/// `x^q ≡ x (mod q)`. `None` when `q` is outside `2..=4096` (not checked).
///
/// The identity holds for every prime. It also holds for some composites
/// (561 is the smallest Carmichael number), so a `true` result is not a
/// primality certificate. A `false` result does prove `q` is composite.
pub fn fermat_identity_holds(q: u64) -> Option<bool> {
    if !(2..=4096).contains(&q) {
        return None;
    }
    for x in 0..q {
        if pow_mod(x, q, q) != x {
            return Some(false);
        }
    }
    Some(true)
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogCirclePoint {
    pub prime: u64,
    pub vertical_frequency_r: f64,
    pub folded_r: f64,
    pub angle_rad: f64,
    pub thermal_amplitude: f64,
}

pub fn prime_log_circle(n: u64, q: u64, temperature_h: f64) -> Vec<LogCirclePoint> {
    let temperature_h = if temperature_h.is_finite() {
        temperature_h.max(0.0)
    } else {
        0.0
    };
    let mut points = Vec::new();
    for (prime, exponent) in factorize(n) {
        let r = (prime as f64).ln();
        let Some(folded) = fold_frequency(r, q) else {
            continue;
        };
        let Some(angle) = log_circle_angle(r, q) else {
            continue;
        };
        points.push(LogCirclePoint {
            prime,
            vertical_frequency_r: r,
            folded_r: folded,
            angle_rad: angle,
            thermal_amplitude: (exponent as f64) * (prime as f64).powf(-temperature_h),
        });
    }
    points
}

/// Bosonic mean occupation `1/(e^z - 1)`, the sum of damped powers
/// `Σ_{i>=1} e^{-i z}`. Undefined (infinite) for `z <= 0`.
pub fn bose_einstein_occupation(z: f64) -> f64 {
    if !z.is_finite() || z <= 0.0 {
        return f64::INFINITY;
    }
    1.0 / (z.exp() - 1.0)
}

/// Partial sum `Σ_{i=1}^{terms} e^{-i z}`. Converges to the bosonic occupation.
pub fn bose_partial_sum(z: f64, terms: usize) -> f64 {
    if !z.is_finite() || z <= 0.0 {
        return f64::INFINITY;
    }
    if terms == 0 {
        return 0.0;
    }
    let decay = (-z).exp();
    let mut term = decay;
    let mut sum = 0.0;
    for _ in 0..terms {
        sum += term;
        term *= decay;
        if term == 0.0 {
            break;
        }
    }
    sum
}

/// Fermionic mean occupation of one slot, `1/(e^z + 1)`.
///
/// Two states only: empty, weight 1, and occupied, weight `e^{-z}`.
/// The occupied probability is `e^{-z} / (1 + e^{-z})`.
pub fn fermi_dirac_occupation(z: f64) -> f64 {
    if !z.is_finite() {
        return f64::NAN;
    }
    if z >= 0.0 {
        let e = (-z).exp();
        e / (1.0 + e)
    } else {
        1.0 / (z.exp() + 1.0)
    }
}

/// `(partition function, occupation)` of a single exterior slot.
pub fn fermi_two_state(z: f64) -> (f64, f64) {
    if !z.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let weight = if z >= 0.0 { (-z).exp() } else { 1.0 / z.exp() };
    let partition = 1.0 + weight;
    (partition, weight / partition)
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrimeStatistics {
    pub prime: u64,
    pub exponent: u32,
    /// Toy fugacity parameter `z = h * ln(p)`. Not a physical chemical potential.
    pub z: f64,
    pub bosonic: f64,
    pub fermionic: f64,
    /// The observed exponent is 0 or 1, i.e. this slot looks "exterior".
    pub exterior_slot: bool,
}

pub fn prime_power_statistics(n: u64, temperature_h: f64) -> Vec<PrimeStatistics> {
    let temperature_h = if temperature_h.is_finite() {
        temperature_h
    } else {
        0.0
    };
    factorize(n)
        .into_iter()
        .map(|(prime, exponent)| {
            let z = temperature_h * (prime as f64).ln();
            PrimeStatistics {
                prime,
                exponent,
                z,
                bosonic: bose_einstein_occupation(z),
                fermionic: fermi_dirac_occupation(z),
                exterior_slot: exponent <= 1,
            }
        })
        .collect()
}

/// Samples `(z, bosonic, fermionic)` on a uniform grid. Non-positive `z` is skipped.
pub fn statistics_curve(z_min: f64, z_max: f64, points: usize) -> Vec<(f64, f64, f64)> {
    let points = points.clamp(2, 256);
    let z_min = if z_min.is_finite() {
        z_min.max(1e-3)
    } else {
        0.2
    };
    let z_max = if z_max.is_finite() {
        z_max.max(z_min)
    } else {
        z_min
    };
    (0..points)
        .map(|i| {
            let t = i as f64 / (points - 1) as f64;
            let z = z_min + (z_max - z_min) * t;
            (z, bose_einstein_occupation(z), fermi_dirac_occupation(z))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerfulScan {
    pub limit: u64,
    /// Count of powerful `n` with `1 <= n <= limit` (includes 1).
    pub powerful_count: u64,
    pub consecutive_pairs: Vec<(u64, u64)>,
    pub consecutive_triples: Vec<(u64, u64, u64)>,
}

/// Finite scan for consecutive powerful numbers on `1..=limit`.
///
/// The Erdős–Mollin–Walsh conjecture says no three powerful numbers are
/// consecutive. A empty `consecutive_triples` list up to `limit` is a check
/// inside that bound, not a proof. `limit` is capped at 500_000.
pub fn scan_consecutive_powerful(limit: u64) -> PowerfulScan {
    let limit = limit.min(500_000);
    if limit == 0 {
        return PowerfulScan {
            limit: 0,
            powerful_count: 0,
            consecutive_pairs: Vec::new(),
            consecutive_triples: Vec::new(),
        };
    }
    let n = limit as usize;
    let mut is_prime_sieve = vec![true; n + 1];
    is_prime_sieve[0] = false;
    is_prime_sieve[1] = false;
    let mut p = 2usize;
    while p * p <= n {
        if is_prime_sieve[p] {
            let mut m = p * p;
            while m <= n {
                is_prime_sieve[m] = false;
                if m > n - p {
                    break;
                }
                m += p;
            }
        }
        p += 1;
    }

    let mut powerful = vec![true; n + 1];
    powerful[0] = false;
    for (p, is_p) in is_prime_sieve.iter().enumerate().skip(2) {
        if !is_p {
            continue;
        }
        let p2 = p.saturating_mul(p);
        let mut m = p;
        while m <= n {
            if p2 > n || !m.is_multiple_of(p2) {
                powerful[m] = false;
            }
            if m > n - p {
                break;
            }
            m += p;
        }
    }

    let mut consecutive_pairs = Vec::new();
    let mut consecutive_triples = Vec::new();
    let mut powerful_count = 0u64;
    for (i, is_pow) in powerful.iter().enumerate().skip(1) {
        if !is_pow {
            continue;
        }
        powerful_count += 1;
        if i < n && powerful[i + 1] {
            consecutive_pairs.push((i as u64, (i + 1) as u64));
        }
        if i + 1 < n && powerful[i + 1] && powerful[i + 2] {
            consecutive_triples.push((i as u64, (i + 1) as u64, (i + 2) as u64));
        }
    }
    PowerfulScan {
        limit,
        powerful_count,
        consecutive_pairs,
        consecutive_triples,
    }
}

/// Full toy report for one integer. Safe to serialize; it carries no Bayes factor.
#[derive(Debug, Clone)]
pub struct SpectralReport {
    pub n: u64,
    pub temperature_h: f64,
    pub fold_modulus_q: u64,
    pub derivative: DerivativeReport,
    pub spectrum: IntegerSpectrum,
    pub statistics: Vec<PrimeStatistics>,
    pub log_circle: Vec<LogCirclePoint>,
    pub digits_least_first: Vec<u32>,
    pub log_period: f64,
    pub fermat_identity_holds: Option<bool>,
    pub q_is_prime: bool,
    pub residue_digit_place0: u32,
    pub jet: TwoWindowDemo,
    pub statistics_curve: Vec<(f64, f64, f64)>,
    pub powerful_scan: PowerfulScan,
    pub summary: String,
}

fn clamp_temperature(temperature_h: f64) -> f64 {
    if temperature_h.is_finite() {
        temperature_h.clamp(0.0, 20.0)
    } else {
        1.0
    }
}

fn clamp_modulus(q: u64) -> u64 {
    if q < 2 {
        7
    } else {
        q
    }
}

pub fn analyze_spectral_integer(n: u64, temperature_h: f64, modulus_q: u64) -> SpectralReport {
    let temperature_h = clamp_temperature(temperature_h);
    let q = clamp_modulus(modulus_q);
    let derivative = analyze_derivative(n);
    let spectrum = integer_spectrum(n, temperature_h, 64);
    let statistics = prime_power_statistics(n, temperature_h);
    let log_circle = prime_log_circle(n, q, temperature_h);
    let digits_least_first = base_q_digits(n, q);
    let log_period = log_circle_period(q).unwrap_or(0.0);
    let residue_digit_place0 = residue_digit_from_window(n, q, 0).unwrap_or(0);
    let jet = two_window_demo(n);
    let powerful_scan = scan_consecutive_powerful(300);
    let summary = summary_line(&derivative, &jet);
    SpectralReport {
        n,
        temperature_h,
        fold_modulus_q: q,
        derivative,
        spectrum,
        statistics,
        log_circle,
        digits_least_first,
        log_period,
        fermat_identity_holds: fermat_identity_holds(q),
        q_is_prime: is_prime(q),
        residue_digit_place0,
        jet,
        statistics_curve: statistics_curve(0.25, 4.0, 24),
        powerful_scan,
        summary,
    }
}

fn summary_line(derivative: &DerivativeReport, jet: &TwoWindowDemo) -> String {
    let lit = if derivative.lit_primes.is_empty() {
        "none".to_string()
    } else {
        derivative
            .lit_primes
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "{n} is {class}: arithmetic derivative {deriv} lights primes [{lit}]. Order-1 product {left}*{right} has ξ={xi}, ξ²={xi2}. Speculative toy, not P(Simulation) evidence.",
        n = derivative.n,
        class = derivative.class.as_str(),
        deriv = derivative.derivative,
        lit = lit,
        left = jet.left_n,
        right = jet.right_n,
        xi = jet.product.xi,
        xi2 = jet.product.xi2,
    )
}

fn json_finite(v: f64) -> String {
    if v.is_finite() {
        json_f64(v)
    } else {
        "null".to_string()
    }
}

fn json_opt_bool(v: Option<bool>) -> String {
    match v {
        Some(true) => "true".to_string(),
        Some(false) => "false".to_string(),
        None => "null".to_string(),
    }
}

impl SpectralReport {
    pub fn to_json(&self) -> String {
        let layers: Vec<String> = self
            .derivative
            .layers
            .iter()
            .map(|layer| {
                format!(
                    "{{\"prime\":{},\"exponent\":{},\"derivative_valuation\":{},\"layer_lit\":{}}}",
                    layer.prime, layer.exponent, layer.derivative_valuation, layer.layer_lit
                )
            })
            .collect();
        let lit: Vec<String> = self
            .derivative
            .lit_primes
            .iter()
            .map(|p| p.to_string())
            .collect();
        let factors: Vec<String> = self
            .statistics
            .iter()
            .zip(self.spectrum.tones.iter())
            .map(|(stat, tone)| {
                format!(
                    "{{\"prime\":{},\"exponent\":{},\"vertical_frequency_r\":{},\"thermal_amplitude\":{},\"fft_bin\":{},\"z\":{},\"bosonic\":{},\"fermionic\":{},\"exterior_slot\":{}}}",
                    stat.prime,
                    stat.exponent,
                    json_f64(tone.vertical_frequency_r),
                    json_f64(tone.thermal_amplitude),
                    tone.fft_bin,
                    json_f64(stat.z),
                    json_finite(stat.bosonic),
                    json_finite(stat.fermionic),
                    stat.exterior_slot
                )
            })
            .collect();
        let power: Vec<String> = self.spectrum.power.iter().copied().map(json_f64).collect();
        let frequency_r: Vec<String> = self
            .spectrum
            .frequency_r
            .iter()
            .copied()
            .map(json_f64)
            .collect();
        let circle: Vec<String> = self
            .log_circle
            .iter()
            .map(|point| {
                format!(
                    "{{\"prime\":{},\"r\":{},\"folded_r\":{},\"angle_rad\":{},\"amplitude\":{}}}",
                    point.prime,
                    json_f64(point.vertical_frequency_r),
                    json_f64(point.folded_r),
                    json_f64(point.angle_rad),
                    json_f64(point.thermal_amplitude)
                )
            })
            .collect();
        let digits: Vec<String> = self
            .digits_least_first
            .iter()
            .map(|d| d.to_string())
            .collect();
        let curve: Vec<String> = self
            .statistics_curve
            .iter()
            .map(|(z, be, fd)| {
                format!(
                    "{{\"z\":{},\"bose_einstein\":{},\"fermi_dirac\":{}}}",
                    json_f64(*z),
                    json_finite(*be),
                    json_finite(*fd)
                )
            })
            .collect();
        let pairs: Vec<String> = self
            .powerful_scan
            .consecutive_pairs
            .iter()
            .map(|(a, b)| format!("[{a},{b}]"))
            .collect();
        let triples: Vec<String> = self
            .powerful_scan
            .consecutive_triples
            .iter()
            .map(|(a, b, c)| format!("[{a},{b},{c}]"))
            .collect();
        format!(
            "{{\
\"status\":{status},\
\"source\":{source},\
\"source_note\":{note},\
\"feeds_simulation_posterior\":false,\
\"n\":{n},\
\"temperature_h\":{h},\
\"fold_modulus_q\":{q},\
\"q_is_prime\":{q_prime},\
\"arithmetic_class\":{class},\
\"squarefree\":{sq},\
\"powerful\":{pw},\
\"arithmetic_derivative\":{deriv},\
\"lit_primes\":[{lit}],\
\"max_layer\":{max_layer},\"gcd_with_derivative\":{gcd},\
\"layers\":[{layers}],\
\"factors\":[{factors}],\
\"unit_amplitude\":{unit},\
\"spectrum_bins\":{bins},\
\"nyquist_r\":{nyquist},\
\"power\":[{power}],\
\"frequency_r\":[{frequency_r}],\
\"fermat_identity_holds\":{fermat},\
\"log_circle_period\":{period},\
\"base_q_digits_least_first\":[{digits}],\
\"residue_digit_place0\":{digit0},\
\"log_circle\":[{circle}],\
\"statistics_curve\":[{curve}],\
\"jet\":{{\"left_n\":{left},\"right_n\":{right},\"value\":{jv},\"xi\":{xi},\"xi2\":{xi2},\"overflow\":{ov},\"matches_derivative\":{matches},\"second_layer_lit\":{layer}}},\
\"powerful_scan_limit\":{scan_limit},\
\"powerful_count_to_limit\":{scan_count},\
\"powerful_pairs_to_limit\":[{pairs}],\
\"powerful_triples_to_limit\":[{triples}],\
\"emw_note\":{emw},\
\"summary\":{summary}\
}}",
            status = json_str(STATUS),
            source = json_str(SOURCE_URL),
            note = json_str(
                "Unverified social-media claim of an OpenAI result called Arithmetic Tensor Geometry, extended to a spectral picture of the integers. Toy models only. Not used as P(Simulation) evidence.",
            ),
            n = self.n,
            h = json_f64(self.temperature_h),
            q = self.fold_modulus_q,
            q_prime = self.q_is_prime,
            class = json_str(self.derivative.class.as_str()),
            sq = self.derivative.squarefree,
            pw = self.derivative.powerful,
            deriv = self.derivative.derivative,
            lit = lit.join(","),
            max_layer = self.derivative.max_layer,
            gcd = self.derivative.gcd_with_n,
            layers = layers.join(","),
            factors = factors.join(","),
            unit = json_f64(self.spectrum.unit_amplitude),
            bins = self.spectrum.bins,
            nyquist = json_f64(self.spectrum.nyquist_r),
            power = power.join(","),
            frequency_r = frequency_r.join(","),
            fermat = json_opt_bool(self.fermat_identity_holds),
            period = json_f64(self.log_period),
            digits = digits.join(","),
            digit0 = self.residue_digit_place0,
            circle = circle.join(","),
            curve = curve.join(","),
            left = self.jet.left_n,
            right = self.jet.right_n,
            jv = self.jet.product.value,
            xi = self.jet.product.xi,
            xi2 = self.jet.product.xi2,
            ov = self.jet.product.overflow,
            matches = self.jet.matches_derivative,
            layer = self.jet.second_layer_lit,
            scan_limit = self.powerful_scan.limit,
            scan_count = self.powerful_scan.powerful_count,
            pairs = pairs.join(","),
            triples = triples.join(","),
            emw = json_str(
                "Finite check only. The Erdős–Mollin–Walsh conjecture (no three consecutive powerful numbers) is open; this scan is not a proof.",
            ),
            summary = json_str(&self.summary),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pow_u128(base: u64, exp: u32) -> u128 {
        let mut acc = 1u128;
        for _ in 0..exp {
            acc *= u128::from(base);
        }
        acc
    }

    #[test]
    fn power_rule_matches_prime_power_derivative() {
        let cases = [
            (2u64, 1u32),
            (2, 2),
            (2, 3),
            (2, 10),
            (3, 1),
            (3, 5),
            (5, 4),
            (7, 2),
            (11, 3),
        ];
        for (p, m) in cases {
            let n = p.pow(m);
            let expected = u128::from(m) * pow_u128(p, m - 1);
            assert_eq!(prime_power_derivative(p, m), expected, "p={p} m={m}");
            assert_eq!(arithmetic_derivative(n), expected, "n={n}");
            if m == 1 {
                assert_eq!(expected, 1, "a simple prime differentiates to 1");
            }
        }
        assert_eq!(arithmetic_derivative(0), 0);
        assert_eq!(arithmetic_derivative(1), 0);
        // p^2 -> 2p stays divisible by p.
        assert_eq!(arithmetic_derivative(9), 6);
        assert!(6u128.is_multiple_of(3));
        assert_eq!(arithmetic_derivative(4), 4);
        assert!(4u128.is_multiple_of(2));
    }

    #[test]
    fn leibniz_rule_matches_derivative_of_the_product() {
        let pairs = [
            (2u64, 3u64),
            (4, 3),
            (4, 9),
            (8, 9),
            (6, 35),
            (12, 18),
            (7, 49),
            (16, 81),
            (1, 36),
            (30, 7),
            (2, 2),
        ];
        for (a, b) in pairs {
            let product = a * b;
            let by_rule =
                arithmetic_derivative(a) * u128::from(b) + u128::from(a) * arithmetic_derivative(b);
            assert_eq!(arithmetic_derivative(product), by_rule, "{a}*{b}");
            let jet = order1_product(Order1Window::from_integer(a), Order1Window::from_integer(b));
            assert!(!jet.overflow);
            assert_eq!(jet.value, u128::from(product));
            assert_eq!(jet.xi, by_rule);
            assert_eq!(jet.xi2, arithmetic_derivative(a) * arithmetic_derivative(b));
        }
    }

    #[test]
    fn gcd_with_derivative_characterizes_squarefree_numbers() {
        for n in 1..=4000 {
            let g = gcd_u128(u128::from(n), arithmetic_derivative(n));
            assert_eq!(g == 1, is_squarefree(n), "n={n}");
            let report = analyze_derivative(n);
            let lit = report.layers.iter().filter(|layer| layer.layer_lit).count();
            let omega = report.layers.len();
            if is_squarefree(n) {
                assert_eq!(lit, 0, "n={n}");
                assert_eq!(report.max_layer, 0, "n={n}");
            } else {
                assert!(lit >= 1, "n={n}");
                assert!(report.max_layer >= 1, "n={n}");
            }
            if n > 1 && is_powerful(n) {
                assert_eq!(
                    lit, omega,
                    "every prime of a powerful number lights a layer, n={n}"
                );
            }
        }
    }

    #[test]
    fn classification_separates_squarefree_powerful_and_mixed() {
        assert_eq!(arithmetic_class(0), ArithmeticClass::Zero);
        assert_eq!(arithmetic_class(1), ArithmeticClass::Unit);
        assert!(is_squarefree(1) && is_powerful(1));
        for n in [2u64, 3, 6, 30, 210] {
            assert_eq!(arithmetic_class(n), ArithmeticClass::Squarefree, "{n}");
            assert!(!two_window_demo(n).second_layer_lit, "{n}");
        }
        for n in [4u64, 8, 9, 16, 36, 72, 288] {
            assert_eq!(arithmetic_class(n), ArithmeticClass::Powerful, "{n}");
            let demo = two_window_demo(n);
            assert!(demo.second_layer_lit, "{n}");
            assert!(demo.matches_derivative, "{n}");
            assert!(!demo.product.overflow, "{n}");
        }
        for n in [12u64, 18, 24, 48, 75] {
            assert_eq!(arithmetic_class(n), ArithmeticClass::Mixed, "{n}");
            assert!(two_window_demo(n).second_layer_lit, "{n}");
        }
        // 6 = (2, 1) * (3, 1) -> ξ² = 1, derivative 5 shares no factor with 6.
        let semiprime =
            order1_product(Order1Window::from_integer(2), Order1Window::from_integer(3));
        assert_eq!((semiprime.value, semiprime.xi, semiprime.xi2), (6, 5, 1));
        // 36 = (4, 4) * (9, 6) -> ξ = 60, still divisible by 2 and by 3.
        let powerful = order1_product(Order1Window::from_integer(4), Order1Window::from_integer(9));
        assert_eq!((powerful.value, powerful.xi, powerful.xi2), (36, 60, 24));
        assert!(powerful.xi.is_multiple_of(2));
        assert!(powerful.xi.is_multiple_of(3));
    }

    #[test]
    fn bose_and_fermi_tails_match_closed_forms() {
        let z = 2.0_f64.ln();
        assert!((bose_einstein_occupation(z) - 1.0).abs() < 1e-12);
        assert!((fermi_dirac_occupation(z) - 1.0 / 3.0).abs() < 1e-12);
        assert!((bose_partial_sum(z, 60) - 1.0).abs() < 1e-12);

        let be = 1.0 / (1.0_f64.exp() - 1.0);
        assert!((bose_einstein_occupation(1.0) - be).abs() < 1e-12);
        assert!((bose_partial_sum(1.0, 80) - be).abs() < 1e-10);
        let fd = 1.0 / (1.0_f64.exp() + 1.0);
        assert!((fermi_dirac_occupation(1.0) - fd).abs() < 1e-12);
        let (partition, occ) = fermi_two_state(1.0);
        assert!((partition - (1.0 + (-1.0_f64).exp())).abs() < 1e-12);
        assert!((occ - fd).abs() < 1e-12);

        assert!((fermi_dirac_occupation(0.0) - 0.5).abs() < 1e-12);
        assert!(bose_einstein_occupation(0.0).is_infinite());
        assert!(bose_partial_sum(0.0, 10).is_infinite());

        let z3 = 3.0_f64.ln();
        assert!((bose_einstein_occupation(z3) - 0.5).abs() < 1e-12);
        assert!((fermi_dirac_occupation(z3) - 0.25).abs() < 1e-12);
        assert!(fermi_dirac_occupation(2.0) < bose_einstein_occupation(2.0));
    }

    #[test]
    fn fermat_fold_has_period_log_q_and_one_period_recovers_a_digit() {
        let q = 7u64;
        let period = log_circle_period(q).unwrap();
        assert!((period - 7.0_f64.ln()).abs() < 1e-12);
        let r = 1.2345;
        let base = fold_frequency(r, q).unwrap();
        for k in 0..6 {
            let folded = fold_frequency(r + (k as f64) * period, q).unwrap();
            assert!((folded - base).abs() < 1e-9, "k={k}");
            let angle = log_circle_angle(r + (k as f64) * period, q).unwrap();
            let angle0 = log_circle_angle(r, q).unwrap();
            assert!((angle - angle0).abs() < 1e-9);
        }
        assert!((fold_frequency(0.0, q).unwrap()).abs() < 1e-15);
        assert!((fold_frequency(period, q).unwrap()).abs() < 1e-9);
        let negative = fold_frequency(-1.0e-6, q).unwrap();
        assert!(negative > 0.0 && negative < period);

        assert_eq!(base_q_digits(246, 10), vec![6, 4, 2]);
        for (place, digit) in base_q_digits(246, 10).into_iter().enumerate() {
            assert_eq!(
                residue_digit_from_window(246, 10, place as u32),
                Some(digit),
                "place {place}"
            );
        }
        assert_eq!(base_q_digits(13, 2), vec![1, 0, 1, 1]);
        assert_eq!(residue_digit_from_window(13, 2, 3), Some(1));
        assert_eq!(residue_digit_from_window(13, 2, 4), Some(0));
        // 36 = 5*7 + 1.
        assert_eq!(base_q_digits(36, 7), vec![1, 5]);
        assert_eq!(residue_digit_from_window(36, 7, 0), Some(1));
        assert_eq!(residue_digit_from_window(36, 7, 1), Some(5));
    }

    #[test]
    fn fermat_identity_holds_for_primes_and_is_not_a_primality_test() {
        for q in [2u64, 3, 5, 7, 11, 13] {
            assert_eq!(fermat_identity_holds(q), Some(true), "{q}");
            assert!(is_prime(q));
        }
        for q in [4u64, 6, 9, 15, 25, 27, 35] {
            assert_eq!(fermat_identity_holds(q), Some(false), "{q}");
            assert!(!is_prime(q));
        }
        // 561 is composite and still satisfies x^561 ≡ x (mod 561) for every x.
        assert!(!is_prime(561));
        assert_eq!(fermat_identity_holds(561), Some(true));
        assert!(fermat_identity_holds(1).is_none());
    }

    #[test]
    fn spectrum_fft_window_reads_thermal_prime_tones() {
        let spec = integer_spectrum(6, 0.0, 64);
        assert_eq!(spec.bins, 64);
        assert!(
            (spec.power[0] - 1.0).abs() < 1e-8,
            "unit carrier, got {}",
            spec.power[0]
        );
        let tone2 = spec.tones.iter().find(|t| t.prime == 2).unwrap();
        let tone3 = spec.tones.iter().find(|t| t.prime == 3).unwrap();
        assert_eq!(tone2.fft_bin, 4);
        assert_eq!(tone3.fft_bin, 6);
        assert!((spec.power[4] - 1.0).abs() < 1e-8);
        assert!((spec.power[6] - 1.0).abs() < 1e-8);
        for (k, power) in spec.power.iter().enumerate() {
            if k != 0 && k != 4 && k != 6 {
                assert!(*power < 1e-8, "bin {k} leaked {power}");
            }
        }
        let around_two = FrequencyWindow {
            r_min: 2.0_f64.ln() - 0.05,
            r_max: 2.0_f64.ln() + 0.05,
        };
        assert!((window_power(&spec, around_two) - 1.0).abs() < 1e-8);
        assert!((window_thermal_mass(&spec, around_two) - 1.0).abs() < 1e-12);

        let hot = integer_spectrum(2, 1.0, 64);
        assert!((hot.tones[0].thermal_amplitude - 0.5).abs() < 1e-12);
        assert!((hot.power[hot.tones[0].fft_bin] - 0.25).abs() < 1e-8);

        let squared = integer_spectrum(12, 0.0, 64);
        let p2 = squared.tones.iter().find(|t| t.prime == 2).unwrap();
        assert!((p2.thermal_amplitude - 2.0).abs() < 1e-12);
        assert!((squared.power[p2.fft_bin] - 4.0).abs() < 1e-8);

        // 257 = prime > 256 aliases onto the DC bin and adds coherently to the unit.
        let aliased = integer_spectrum(257, 0.0, 64);
        assert_eq!(aliased.tones[0].fft_bin, 0);
        assert!((aliased.power[0] - 4.0).abs() < 1e-6);
    }

    #[test]
    fn powerful_scan_finds_known_pairs_and_no_triple_through_20000() {
        let scan = scan_consecutive_powerful(20_000);
        assert!(scan.consecutive_triples.is_empty());
        for pair in [(8u64, 9u64), (288, 289), (675, 676)] {
            assert!(
                scan.consecutive_pairs.contains(&pair),
                "missing pair {pair:?}"
            );
        }
        assert!(scan.powerful_count > 10);
        assert!(is_powerful(288) && is_powerful(289));
        assert!(!is_powerful(290));
    }

    #[test]
    fn report_json_is_labeled_speculative_and_not_evidence() {
        let report = analyze_spectral_integer(36, 1.0, 7);
        assert_eq!(report.derivative.derivative, 60);
        assert_eq!(report.derivative.class, ArithmeticClass::Powerful);
        assert_eq!(report.derivative.lit_primes, vec![2, 3]);
        assert!(report.jet.matches_derivative);
        assert_eq!(report.fermat_identity_holds, Some(true));
        assert!(report.q_is_prime);
        assert!((report.statistics[0].bosonic - 1.0).abs() < 1e-9);
        assert!((report.statistics[0].fermionic - 1.0 / 3.0).abs() < 1e-9);
        let json = report.to_json();
        assert!(json.starts_with('{') && json.ends_with('}'));
        assert!(json.contains("\"status\":\"experimental-speculative\""));
        assert!(json.contains("2132949789365166278"));
        assert!(json.contains("\"feeds_simulation_posterior\":false"));
        assert!(json.contains("\"arithmetic_derivative\":60"));
        assert!(!json.contains("log_bayes_factor"));
    }
}
