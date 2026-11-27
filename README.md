# Cosmic Runtime v1.0 — 3D Simulation Atlas & Rust/WASM Falsification Engine

A zero-dependency Rust + WebAssembly + Three.js monorepo combining:

1. **[Live 20-Module AAA 3D Atlas](https://ogilthorp3.github.io/cosmic-runtime/)** (`docs/index.html`) — Touch-optimized Three.js 3D explorer for iPad Safari & desktop with 20 interactive modules, 10 custom GLSL shaders, multi-pass bloom, Web Audio synth, wormholes, Documentary Autopilot, and Global Runtime Profiler.
2. **[Live Rust WebAssembly Proof Lab](https://ogilthorp3.github.io/cosmic-runtime/lab.html)** (`docs/lab.html` + `docs/wasm/cosmic_wasm.wasm`) — Runs our compiled **pure-Rust `cosmic-core` physics & falsification engine directly in your browser** via zero-dependency WebAssembly (no backend server required).
3. **Native High-Speed Rust Engine (`cosmic-core` + `crun`)** — Compiles offline with zero external crates and runs millions of Monte Carlo events/sec natively.

---

## Scientific Premise (Honest Empiricism)

A computer simulation alone cannot prove we live inside a simulation—only **real-world empirical observations** can confirm or rule out specific computational-universe hypotheses.

`cosmic-core` implements **7 quantitative, falsifiable physics & information-theoretic test suites** comparing $H_0$ (**continuous, smooth Lorentz-invariant spacetime**) against $H_1$ (**finite-resource computational runtime**) using exact statistics ($Z$-scores, $p$-values, Radix-2 FFT cross-spectra, and marginal Gaussian **Log Bayes Factors** $\ln B_{10}$):

| # | Experiment / Module | Physical Observable | Empirical Status |
|---|---|---|---|
| 1 | **Beane–Davoudi–Savage UHECR Lattice** (`gzk_lattice.rs`) | Cubic $O_h$ sky invariant $K_4 = n_x^4 + n_y^4 + n_z^4$ above the GZK cutoff ($>50\text{ EeV}$) | Real Auger data rules out coarse cubic grids ($a \gtrsim 10^{-27}\text{ m}$) |
| 2 | **Bell–CHSH & Lazy Rendering** (`bell_chsh.rs`) | LHV ($|S|\le 2$) vs. Non-Spatial ER=EPR Heap ($|S|\to 2\sqrt{2}$, 0 FTL packets) vs. Quantized-Bit Runtime + Campbell duality $V^2 + D^2 \le 1$ | Loophole-free tests match Tsirelson's $2\sqrt{2}$; bounds angular bit depth |
| 3 | **Hogan Holographic Interferometer FFT** (`holometer.rs`) | Dual-interferometer Welch Cross-PSD via pure-Rust Radix-2 Cooley–Tukey FFT below $f_c = c/(2L)$ | Fermilab Holometer excludes naive 1-Planck pixel noise at $4.6\sigma$; QUEST/GQuEST test deeper scales |
| 4 | **Chandrasekaran Type I Null-Cone Diamond** (`null_cone.rs`) | Simpson-integrated Raychaudhuri shear clock delay $\bar{u}_*$, Type I finite $\dim\mathcal{H}_{\mathscr{D}}$, convergent $\mathrm{Li}_2(e^{-2i/s})/(2s^2)$ graviton loops, Sen's $\frac{106}{45}\ln s$ entropy, complex `ER=EPR` factorization | Structurally viable non-lattice finite-state architecture (*arXiv:2611.34924*) |
| 5 | **Adinkra `[8,4,4]` & HaPPY `[[5,1,3]]` QECC** (`qecc_adinkra.rs`) | Exhaustive verification of doubly-even self-dual Extended Hamming $e_8$ + holographic erasure phase transition at $p_c = 0.50$ | Structurally viable holographic error-correcting geometry |
| 6 | **3D Lazy Universe & Infodynamics GC** (`infodynamics.rs`) | $N^3$ SpatialShard lazy evaluation vs. eager full-volume cost, Bekenstein–Hawking horizon collapse, GR Schwarzschild clock-throttling fit ($R^2 \approx 0.9996$), Landauer heat $k_B T \ln 2$ | Demonstrates $100\times$–$200\times+$ compute compression & emergent time dilation |
| 7 | **Unified Bayesian Evidence Aggregator** (`bayesian.rs`) | Combined empirical $\sum \ln B_{10}$, posterior $P(H_{\text{sim}}\mid D)$ across skeptical (`1%`), user, and Bostrom (`80%`) priors, plus Synthetic Anomaly modes to verify $>5\sigma$ detector sensitivity | Separates empirical anomaly channels from architectural consistency |

---

## Quick Start (Native Rust CLI `crun`)

Zero external crate dependencies — compiles in seconds on macOS, Linux, and Windows:

```bash
# Run all 15 unit tests (physics, FFT, QECC, Bayesian calibration)
cargo test --workspace

# Run the full 7-experiment falsification suite (real-world baseline vs. synthetic anomaly modes)
cargo run --release --bin crun -- prove --mode baseline --samples 20000
cargo run --release --bin crun -- prove --mode lattice --samples 20000
cargo run --release --bin crun -- prove --mode holo --samples 20000

# Run high-throughput native Rust benchmark
cargo run --release --bin crun -- bench

# Run a single experiment as JSON
cargo run --release --bin crun -- exp gzk 50000 0.30

# Interactive runtime REPL
cargo run --release --bin crun -- repl

# Serve both the 3D Atlas & Rust WASM Proof Lab locally (and to iPad Safari over Wi-Fi)
cargo run --release --bin crun -- serve 8080
```

## Rebuild the WebAssembly Engine Locally

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release -p cosmic-wasm
cp target/wasm32-unknown-unknown/release/cosmic_wasm.wasm docs/wasm/cosmic_wasm.wasm
```

GitHub Actions (`.github/workflows/pages.yml`) automatically compiles the release `.wasm` binary and deploys `./docs` to GitHub Pages on every push to `main`.
