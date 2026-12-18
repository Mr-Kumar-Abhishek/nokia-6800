# COCOMO II.2000 Post-Architecture Report — Nokia 6800 Rust OS (`nokia-6800`)

**Project:** `nokia-6800` (`#![no_std]` `#![no_main]` Bare-Metal Rust OS for Nokia 6800)  
**Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)  
**Total Size:** **3,612 SLOC** (`3.612 KSLOC`) across 44 source, linker, build, and CI files (`4,206` physical lines)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component | Files | Physical Lines | Non-Comment SLOC | Share |
|---|---:|---:|---:|---:|
| `n6800-arch` | 5 | 366 | 276 | 7.6% |
| `n6800-drivers` | 10 | 1,305 | 1,105 | 30.6% |
| `n6800-kernel` | 6 | 787 | 677 | 18.7% |
| `n6800-os` | 17 | 1,452 | 1,314 | 36.4% |
| `linker + build + CI/CD` | 6 | 296 | 240 | 6.6% |
| **Total** | **44** | **4,206** | **3,612** | **100.0%** |

---

## 2. Scale Factors (`E`)

Using standard COCOMO II.2000 nominal scale factor ratings (`ΣSF = 18.97`):

| Scale Factor | Rating | Value |
|---|---|---:|
| `PREC` (Precedentedness) | Nominal | 3.72 |
| `FLEX` (Development Flexibility) | Nominal | 3.04 |
| `RESL` (Architecture / Risk Resolution) | Nominal | 4.24 |
| `TEAM` (Team Cohesion) | Nominal | 3.29 |
| `PMAT` (Process Maturity) | Nominal | 4.68 |
| **Sum (`ΣSF`)** | | **18.97** |

$$E = B + 0.01 \times \sum_{j=1}^{5} SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$$

$$F = D + 0.2 \times (E - B) = 0.28 + 0.2 \times (1.0997 - 0.91) = 0.31794$$

---

## 3. Effort Adjustment Factor (`EAF`)

For an embedded `#![no_std]` bare-metal OS with strict memory, timing, and hardware-spec constraints:

| Cost Driver | Rating | Multiplier | Rationale |
|---|---|---:|---|
| `RELY` (Required Reliability) | High | 1.10 | Bare-metal kernel, CRC32 `Dct4Fs` persistence, no OS safety net |
| `CPLX` (Product Complexity) | High | 1.17 | Boot assembly, MMIO drivers, RTOS scheduler, Java MIDP VM, 90° rotation |
| `TIME` (Execution Time Constraint) | High | 1.11 | Deterministic IRQ/event loop & audio/FM/LCD refresh |
| `STOR` (Main Storage Constraint) | High | 1.05 | 5 MB flash & 256 KB SRAM static budget (zero heap) |
| All other drivers | Nominal | 1.00 | Standard baseline |
| **Combined `EAF`** | | **1.50** | `1.10 × 1.17 × 1.11 × 1.05 ≈ 1.500` |

---

## 4. Effort, Schedule & Staffing Estimates

$$\text{PM} = A \times (\text{KSLOC})^E \times \text{EAF}, \qquad \text{TDEV} = C \times (\text{PM})^F, \qquad \text{Staff} = \frac{\text{PM}}{\text{TDEV}}$$

| Scenario | `EAF` | Effort (`PM`) | Schedule (`TDEV`) | Average Staffing |
|---|---:|---:|---:|---:|
| **Nominal Baseline** | 1.00 | **12.07 Person-Months** | **8.10 Months** | **1.49 FTE** |
| **Embedded Bare-Metal OS** | 1.50 | **18.10 Person-Months** | **9.22 Months** | **1.96 FTE** |

---

## 5. Firmware & Quality Metrics

- **Compiled Firmware Binary (`n6800-os.bin`)**: `70,464` bytes / `5,242,880` bytes (`1.34%` of Nokia 6800 5 MB internal NOR flash)
- **Automated Verification**: `19` passing unit tests across all 4 crates (`n6800-arch`, `n6800-drivers`, `n6800-kernel`, `n6800-os`)
- **Dual-Target CI/CD**: Automated builds for `aarch64-unknown-none` and Nokia DCT-4 `armv4t-none-eabi`
