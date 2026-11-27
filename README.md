# Cosmic Runtime v2.0 — 3D Simulation Atlas, Real Pierre Auger Data & 100k-World Rust/WASM Probability Engine

A zero-dependency Rust + WebAssembly + Three.js monorepo connecting:

1. **[Live 20-Module AAA 3D Atlas](https://ogilthorp3.github.io/cosmic-runtime/)** (`docs/index.html`) — Touch-optimized Three.js 3D explorer for iPad Safari & desktop with 20 interactive modules, 10 custom GLSL shaders, multi-pass HDR bloom, procedural Web Audio synth, wormholes, Documentary Autopilot, and Global Runtime Profiler.
2. **[Live Real-Data Rust WASM Proof Lab](https://ogilthorp3.github.io/cosmic-runtime/lab.html)** (`docs/lab.html` + `docs/wasm/cosmic_wasm.wasm`) — Runs compiled **pure-Rust `cosmic-core` directly in your browser** (zero backend server) featuring:
   - **100,000-World Hierarchical Monte Carlo $P(\text{We Are in a Simulation} \mid \text{Real Data})$** fusing Bostrom (2003), Kipping (2020) Bayesian non-spawner conditioning, Lazy/Holographic thermodynamic compute feasibility, and live empirical likelihood updates from real astrophysics & quantum experiments.
   - **Live Real Pierre Auger Observatory Open Data Ingestion** — embeds all **2,635 real ultra-high-energy cosmic rays** ($32.0$–$165.5\text{ EeV}$, 2004–2020, *ApJ 935 170*, Zenodo DOI `10.5281/zenodo.6504276`) with exposure-matched Right-Ascension scrambling, 64-orientation $SO(3)$ blind cubic-lattice search, look-elsewhere-corrected post-trial $p$-value, 95% CL grid-spacing bound, and drag-and-drop custom CSV upload!
   - **6 Interactive Falsification Workbenches** (GZK Lattice Injection, Bell–CHSH ER=EPR Heap + Lazy Duality, Hogan Holometer Pure-Rust Radix-2 FFT, Chandrasekaran Type I Null-Cone Causal Diamond + $\mathrm{Li}_2$ Spiral, Adinkra `[8,4,4]` + HaPPY `[[5,1,3]]` QECC Cliff, and 3D Lazy-Shard Engine + GR Schwarzschild Dilation Fit).
3. **Native High-Speed Rust CLI (`crun`)** — Compiles offline with zero external crates.

---

## Real Open-Science Datasets & Empirical Bounds Integrated

| Dataset / Experiment | Citation / Provenance | How It Enters the Engine |
|---|---|---|
| **Pierre Auger Observatory Phase One (2,635 UHECRs > 32 EeV)** | *ApJ* 935, 170 (2022) • [Zenodo DOI 10.5281/zenodo.6504276](https://doi.org/10.5281/zenodo.6504276) | Embedded in `docs/data/auger_2022_uhecr.csv` & analyzed live via exposure-matched RA scrambling + 64-orientation $O_h$ cubic-lattice scan |
| **LHAASO GRB 221009A ("BOAT" TeV Photons)** | *Phys. Rev. Lett.* 133, 071501 (2024) | Linear Lorentz Invariance Violation $E_{\text{QG},1} > 10\,E_{\text{Planck}}$; quadratic $E_{\text{QG},2} \gtrsim 6\times 10^{-8} E_{\text{Planck}}$ |
| **Fermilab Holometer (Dual 39 m Interferometers)** | Chou et al., *Class. Quantum Grav.* 34, 165005 (2017) | Excludes canonical 1-Planck transverse holographic jitter at $4.6\sigma$ |
| **ETH Zurich Loophole-Free Superconducting Bell Test** | Storz et al., *Nature* 617, 265 (2023) | $S = 2.0747 \pm 0.0033$ ($>22\sigma$ violation of local realism, $p < 10^{-108}$, 30 m cryogenic link) |

---

## Quick Start (Native Rust CLI `crun`)

```bash
# Run all 17 workspace unit tests (real Auger catalog, 100k MC probability, FFT, QECC, Bell, Null-Cone)
cargo test --workspace

# Run exposure-corrected O_h cubic-lattice scan on 2,635 REAL Pierre Auger cosmic rays
cargo run --release --bin crun -- auger --emin 32 --scrambles 400
cargo run --release --bin crun -- auger --emin 50 --scrambles 400

# Run 100,000-world Monte Carlo P(Simulation | Real Data) across presets
cargo run --release --bin crun -- prob --preset consensus
cargo run --release --bin crun -- prob --preset kipping
cargo run --release --bin crun -- prob --preset skeptic
cargo run --release --bin crun -- prob --preset bostrom

# Run synthetic anomaly calibration & throughput benchmark
cargo run --release --bin crun -- prove --mode lattice --samples 20000
cargo run --release --bin crun -- bench

# Serve both the 3D Atlas & Real-Data Rust WASM Proof Lab locally (or to iPad Safari over Wi-Fi)
cargo run --release --bin crun -- serve 8080
```
