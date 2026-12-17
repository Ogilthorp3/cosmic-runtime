# Cosmic Runtime v6.0 — Playable Universe Simulator, 20 3D Clues & 10-Dataset NASA/ESA/LIGO Rust WASM Lab

A zero-dependency Rust + WebAssembly + Three.js monorepo built for **both curious teenagers and theoretical physicists** — accessible from **one single link**:

1. **[Unified Simulation Investigation & Arcade Hub](https://ogilthorp3.github.io/cosmic-runtime/)** (`docs/index.html`) — Single seamless web app combining:
   - **🎮 Playable 60-FPS Rust WASM Video Game (`Cosmic Architect`, `docs/game.html`)** — Run a live `24×24` simulated cosmos under finite GPU heat & Landauer thermodynamics across 6 escalating eras + **3 Playable Boss Waves** (LIGO 3-Merger Stack, Fermi GRB 090510 Storm, 39m ELT + Singularity AI), **Global Daily Seed**, **⚔️ Friend-Challenge Duel Links** (`#game:seed=...&target=...`), God-Mode Sandbox, Matrix X-Ray, and Web Audio synth.
   - **🔭 10 Real Primary-Source NASA / ESA / LIGO / NIST Datasets Analyzed Live in Pure Rust WASM** (zero backend server), including **NASA WMAP 9yr Full-Sky CMB "Axis of Evil" (`2.9°` alignment, `p=0.0012`!)**, **NASA Fermi-LAT `GRB 090510` (670 real photons across 7.3 billion light-years)**, and a **True 3-Black-Hole Coherent LIGO Echo Stack (`GW150914 + GW151226 + GW170814`)**.
   - **🔮 Future Discovery Switchboard (`#lab:sec-future`)** — Flip 8 upcoming tech & physics breakthroughs to watch 50,000-world Rust Monte Carlo surge $P(\text{Sim})$ from `14.1%` to `99.9%+`.
   - **🏆 RPG Investigator Rank, 14 Achievements, 6 Detective Missions, DIY Weekend Quantum Lab & Secret `[π]`/Konami Matrix Rain Easter Egg** — Persistent `localStorage` progression with Apple-style toasts and Shareable Reality Report Card.
   - **20 Interactive 3D Modules** (Three.js, 10 custom GLSL shaders, HDR bloom, Web Audio synth, wormholes, Documentary Autopilot, and Global Runtime Profiler).
2. **[Standalone 10-Dataset Real-Science Rust WASM Proof Lab](https://ogilthorp3.github.io/cosmic-runtime/lab.html)** (`docs/lab.html` + `docs/wasm/cosmic_wasm.wasm`) — Pure-Rust WebAssembly across **10 official open astrophysics & quantum datasets**, **100k-world Monte Carlo**, **Custom IBM Quantum Hex Audit**, **Curious Explorer / Physicist Mode**, and **20-Clue 3D Launcher**.
3. **Native High-Speed Rust CLI (`crun`)** — Compiles offline with zero external crate dependencies (`28/28` unit tests).

---

## All 10 Real Open-Science Datasets Embedded & Analyzed Live

| # | Real Dataset | Official Provenance / DOI | Simulation Clue Tested in Pure Rust / WASM |
|---|---|---|---|
| 1 | **LIGO `GW150914` Strain** (8,192 samples @ 2048 Hz, H1 & L1) | GWOSC GWTC-1 v3 | Whitening + bandpass detects real merger (`13.7σ`, `+7.8 ms` lag) + Abedi Planck-horizon echo comb |
| 2 | **LIGO `GW151226` + `GW170814` Coherent 3-BH Stack** | GWOSC GWTC-1 v2/v3 | Mass-scaled dimensionless ratio `x = Δt / Δt_pred` coherent 3-black-hole echo stack (`R < 0.12`) |
| 3 | **NASA WMAP 9-Year Full-Sky ILC CMB Map** (`3,145,728 → 3,072` px) | NASA LAMBDA (`wmap_ilc_9yr_v5.fits`) | Pure-Rust spherical harmonics reproduce the real **Cosmic "Axis of Evil"** (`ℓ=2` vs `ℓ=3` align within **`2.9°`**, `p = 0.0012`) + antipodal 3-torus correlation |
| 4 | **NASA Fermi-LAT `GRB 090510`** (670 real photons, `z = 0.903`) | NASA HEASARC (`gll_selected_bn090510016_v01.fit`) | Speed-of-light pixel dispersion race across **7.3 billion light-years** ($E_{\text{QG},1} > 4.5 \times 10^{18}\text{ GeV}$) + interactive pixel-lag injection |
| 5 | **ESA Planck PR3 Real CMB TT** ($\ell = 2\dots 2500$ + $\Lambda$CDM) | NASA/IPAC IRSA | Exact non-Gaussian $\chi^2_{2\ell+1}$ test of the `78%` Quadrupole Deficit & compact 3-torus cutoff $\ell_c$ |
| 6 | **Pierre Auger Observatory Phase One** (2,635 real Southern UHECRs) | *ApJ* 935, 170 • Zenodo `6504276` | Exposure-matched RA scrambling + 64-orientation $SO(3)$ blind cubic-lattice $O_h$ scan + CSV upload |
| 7 | **Telescope Array Northern Sky** (72 real Northern UHECRs $> 57\text{ EeV}$) | *ApJL* 790, L21 (2014) | Fused with Auger South into a **99.3% ($4\pi$) full-sky** cubic-lattice test ($a < 2.2 \times 10^{-27}\text{ m}$) |
| 8 | **NIST Randomness Beacon v2.0** (32 pulses = 16,384 real bits + live fetch + IBM Hex paste) | [beacon.nist.gov](https://beacon.nist.gov/beacon/2.0/) | Monobit, Runs, 16,384-pt FFT Spectral, Lag-32 Autocorrelation & **LZ78 Incompressibility** PRNG-glitch hunter |
| 9 | **Keck + VLT Quasar $\Delta\alpha/\alpha$** (295 real absorbers, $z = 0.22\dots 4.18$) | King/Webb/Murphy 2012 • VizieR `74223370` | 12-Gyr redshift drift & exact 4×4 3D spatial dipole (reproducing the `3.83σ` Keck/VLT dipole) |
| 10 | **2MASS Redshift Survey (2MRS)** (10,000 real all-sky 3D galaxies) | Huchra+ 2012 • VizieR `21990026` | Cloud-In-Cell $32^3$ volume + **pure-Rust 3D Radix-2 FFT** testing octree/chunking anisotropy |

Plus published empirical benchmarks from **LHAASO GRB 221009A** (*PRL* 133, 071501, 2024), **Fermilab Holometer** (*CQG* 34, 165005, 2017), and **ETH Zurich Loophole-Free Superconducting Bell Test** (*Nature* 617, 265, 2023).

---

## Quick Start (Native Rust CLI `crun`)

```bash
# Run all 23 workspace unit tests across all 7 real datasets + 6 physics workbenches
cargo test --workspace

# Run the complete 7-dataset real open-science scan + 100,000-world P(Simulation)
cargo run --release --bin crun -- real-all

# Run individual real-data analyzers as JSON
cargo run --release --bin crun -- ligo 0.0      # Real LIGO GW150914 (or 0.25 to inject echoes)
cargo run --release --bin crun -- cmb 0.0       # Real ESA Planck PR3 CMB
cargo run --release --bin crun -- fullsky 57    # Real 4π Auger + Telescope Array fusion
cargo run --release --bin crun -- qrng          # Real NIST Beacon v2 (or `qrng glitch`)
cargo run --release --bin crun -- alpha         # Real King/Webb 2012 Keck+VLT Δα/α
cargo run --release --bin crun -- web 220       # Real 2MRS 10,000-galaxy 32³ 3D FFT

# Run 100,000-world Monte Carlo P(Simulation | Real Data) presets
cargo run --release --bin crun -- prob --preset consensus
cargo run --release --bin crun -- prob --preset kipping
cargo run --release --bin crun -- prob --preset skeptic
cargo run --release --bin crun -- prob --preset bostrom

# Serve the 3D Atlas + Real-Data Rust WASM Proof Lab locally (and to iPad Safari over Wi-Fi)
cargo run --release --bin crun -- serve 8080

# Experimental spectral-integer toy (JSON). Not P(Simulation) evidence.
cargo run --release --bin crun -- spectral 36 1 7
```

---

## Experimental: Spectral Integers

`crun spectral <N> [TEMPERATURE] [Q]` is an **experimental, speculative** toy. It is not a measurement, and it is **not** an input to the Bayesian P(Simulation) waterfall.

The pictures follow an unverified X post, [https://x.com/app0zai/status/2132949789365166278](https://x.com/app0zai/status/2132949789365166278), which claims an OpenAI result called "Arithmetic Tensor Geometry" extended to a spectral framework for the integers. This repository does not treat that claim as established. The module only implements well-defined toys:

- each integer as thermally damped prime-frequency tones (`r = ln p`, amplitude `a p^{-h}`), read back through an FFT frequency window
- a logarithmic circle of period `ln q`, where one full period of the base-`q` axis recovers a residue digit, plus a direct check of `x^q ≡ x (mod q)` (true for primes, and also for some composites such as 561)
- Bose–Einstein `1/(e^z − 1)` versus Fermi–Dirac `1/(e^z + 1)` occupations, as the sum of damped powers versus a single exterior slot
- the arithmetic derivative (`(p^m)' = m p^{m-1}`) and the squarefree / powerful split it detects
- the order-1 jet product `(z + ξ y)` that carries a value and its derivative together

The lab panel is `docs/lab.html#sec-spectral` (from the hub, `#lab:sec-spectral`).
