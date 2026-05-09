# 💸 Soroban Payroll Protocol

A production-ready, open-source decentralized payroll and payment protocol built on [Stellar Soroban](https://soroban.stellar.org). Supports freelancer payments, recurring employee salaries, and cross-border remittances — using any Stellar asset (USDC, XLM, or custom tokens).

[![Stellar](https://img.shields.io/badge/Stellar-Soroban-7B2FBE?style=flat-square&logo=stellar)](https://soroban.stellar.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](LICENSE)
[![Wave Program](https://img.shields.io/badge/Drips-Stellar%20Wave-brightgreen?style=flat-square)](https://www.drips.network/wave/stellar)
[![Contributions Welcome](https://img.shields.io/badge/contributions-welcome-orange.svg?style=flat-square)](CONTRIBUTING.md)

---

## 📦 Contracts

| Contract | Description | Status |
|---|---|---|
| [Payroll](./contracts/payroll) | One-time and batch payments for freelancers & contractors | ✅ Stable |
| [Recurring](./contracts/recurring) | Scheduled recurring salary payments with pause/cancel | ✅ Stable |
| [Remittance](./contracts/remittance) | Cross-border transfers with fee management and corridors | ✅ Stable |

---

## 🚀 Quick Start

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt
```

### Build & Test

```bash
git clone https://github.com/YOUR_ORG/soroban-payroll.git
cd soroban-payroll

# Build all contracts (native, for tests)
cargo build

# Build all contracts to WASM
cargo build --target wasm32-unknown-unknown --release

# Run all tests
cargo test
```

---

## 📂 Project Structure

```
soroban-payroll/
├── Cargo.toml              # Workspace root
├── contracts/
│   ├── payroll/            # Freelancer & contractor one-time/batch payments
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   ├── recurring/          # Recurring salary with schedule management
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   └── remittance/         # Cross-border transfer with corridors & fees
│       ├── Cargo.toml
│       └── src/lib.rs
├── docs/
│   └── WAVE_ISSUES.md      # Pre-written GitHub issues for Wave contributors
└── .github/
    └── workflows/
        └── ci.yml          # CI: build, test, lint
```

---

## 🌍 Use Cases

- **Freelancers** — Get paid instantly in USDC or XLM on milestone completion via `create_payment` + `release_payment`.
- **Employers** — Set up recurring payroll with `create_schedule`; keeper bots call `execute_payment` each period automatically.
- **Remittance** — Send money across borders through registered corridors with transparent, low fees settled on Stellar.

---

## 🤝 Contributing

This project is part of the **Stellar Wave Program** on [Drips](https://www.drips.network/wave/stellar). Contributors earn rewards by resolving tagged issues during Wave sprints.

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and PR guidelines.  
See [docs/WAVE_ISSUES.md](docs/WAVE_ISSUES.md) for ready-to-open bounty issues.

---

## 📄 License

MIT — see [LICENSE](LICENSE) for details.
