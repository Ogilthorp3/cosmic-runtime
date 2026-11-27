# Cosmic Runtime v5.0 — Playable Rust WASM Universe Simulator, 20 3D Clues & 7-Dataset Real-Science Lab

A zero-dependency Rust + WebAssembly + Three.js monorepo built for **both curious teenagers and theoretical physicists** — accessible from **one single link**:

1. **[Unified Simulation Investigation & Arcade Hub](https://ogilthorp3.github.io/cosmic-runtime/)** (`docs/index.html`) — Single seamless web app combining:
   - **🎮 Playable 60-FPS Rust WASM Video Game (`Cosmic Architect`, `docs/game.html`)** — Run a live `24×24` simulated cosmos under finite GPU heat & Landauer thermodynamics across 6 escalating eras (Survival + God-Mode Sandbox), managing Lazy Frustum Culling, Space Grid Precision, Quantum RNG Quality, Black-Hole Time Dilation, ER=EPR Entangled Pairs, and Infodynamics GC Sweeps before humans hit a `5.0σ` Simulation Breach!
   - **🔮 Future Discovery Switchboard (`#lab:sec-future`)** — Flip 8 upcoming tech & physics breakthroughs (Connectome Emulation, Reversible Photonic Hardware, 2045 Conscious Sim, CMB-S4 Matched Circles, LIGO O5 Echoes, Campbell Quantum Eraser, ELT 39m $\Delta\alpha/\alpha$, Vopson Info-Mass) and watch 50,000-world Rust Monte Carlo surge $P(\text{Sim})$ from `14.1%` to `99.9%+`.
   - **🏆 RPG Investigator Rank, 12 Achievements, 6 Detective Missions & Secret `[π]`/Konami Matrix Rain Easter Egg** — Persistent `localStorage` progression with Apple-style achievement toasts and shareable Reality Report Card.
   - **20 Interactive 3D Modules** (Three.js, 10 custom GLSL shaders, HDR bloom, Web Audio synth, wormholes, Documentary Autopilot, and Global Runtime Profiler) + in-page Real-Data Rust WASM Lab Drawer (`?embed=1`).
2. **[Standalone 7-Dataset Real-Science Rust WASM Proof Lab](https://ogilthorp3.github.io/cosmic-runtime/lab.html)** (`docs/lab.html` + `docs/wasm/cosmic_wasm.wasm`) — Pure-Rust WebAssembly across **7 real primary-source datasets**, **100,000-world Monte Carlo**, **Future Discovery Switchboard**, **Curious Explorer / Physicist Mode** toggle, and **20-Clue 3D Launcher**.
3. **Native High-Speed Rust CLI (`crun`)** — Compiles offline with zero external crate dependencies (`25/25` unit tests).

---

## All 7 Real Open-Science Datasets Embedded & Analyzed Live

| # | Real Dataset | Official Provenance / DOI | Simulation Clue Tested in Pure Rust / WASM |
|---|---|---|---|
| 1 | **LIGO `GW150914` Strain** (8,192 samples @ 2048 Hz, H1 & L1) | GWOSC GWTC-1 v3 (`H1` & `L1` 4096 Hz) | Spectral whitening + bandpass detects the real 2015 merger (`13.7σ`, `+7.8 ms` lag), then runs an Abedi-style **Planck-horizon echo comb** (`Δt = 0.2925 s`) with 120 off-source time slides |
| 2 | **ESA Planck PR3 Real CMB TT** ($\ell = 2\dots 2500$ + $\Lambda$CDM) | NASA/IPAC IRSA (`COM_PowerSpect_CMB-TT-full_R3.01.txt`) | Exact non-Gaussian $\chi^2_{2\ell+1}$ cosmic-variance test of the **Quadrupole Deficit** ($D_2 = 225.9$ vs $1016.7\,\mu\text{K}^2$) & compact **3-torus periodic simulation box** cutoff $\ell_c$ |
| 3 | **Pierre Auger Observatory Phase One** (2,635 real Southern UHECRs) | *ApJ* 935, 170 (2022) • [Zenodo 10.5281/zenodo.6504276](https://doi.org/10.5281/zenodo.6504276) | Exposure-matched RA scrambling + 64-orientation $SO(3)$ blind cubic-lattice $O_h$ scan + custom CSV upload |
| 4 | **Telescope Array Northern Sky** (72 real Northern UHECRs $> 57\text{ EeV}$) | Abbasi et al., *ApJL* 790, L21 (2014) (IOP MRT) | Fused with Pierre Auger South to close the Northern blind spot into a **99.3% ($4\pi$) full-sky** cubic-lattice test ($a < 2.2 \times 10^{-27}\text{ m}$) |
| 5 | **NIST Randomness Beacon v2.0** (32 pulses = 16,384 real bits + live fetch) | [beacon.nist.gov/beacon/2.0](https://beacon.nist.gov/beacon/2.0/) | NIST SP 800-22 Monobit, Runs, 16,384-pt Radix-2 FFT Spectral, Lag-32 Autocorrelation & **LZ78 Algorithmic Incompressibility** PRNG-glitch hunter |
| 6 | **Keck + VLT Quasar $\Delta\alpha/\alpha$** (295 real absorbers, $z = 0.22\dots 4.18$) | King, Webb, Murphy et al., *MNRAS* 422, 3370 (2012) • [VizieR 74223370](https://doi.org/10.26093/cds/vizier.74223370) | 12-billion-year WLS redshift drift fit & exact 4×4 3D spatial dipole fit (reproducing the `3.83σ` Keck/VLT dipole toward `RA 258.6°, Dec -65.7°`) |
| 7 | **2MASS Redshift Survey (2MRS)** (10,000 real all-sky 3D galaxies) | Huchra et al., *ApJS* 199, 26 (2012) • [VizieR 21990026](https://doi.org/10.26093/cds/vizier.21990026) | Cloud-In-Cell mass assignment onto a $32^3$ comoving volume + **pure-Rust 3D Radix-2 FFT** testing gigaparsec octree/chunking anisotropy ($P_{\text{axis}}/P_{\text{diag}}$) vs. RA-scrambled nulls |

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
```
