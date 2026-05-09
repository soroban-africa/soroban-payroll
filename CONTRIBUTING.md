# Contributing to Soroban Payroll Protocol

Thank you for your interest! This project participates in the **Stellar Wave Program** on [Drips](https://www.drips.network/wave/stellar), where contributors earn points redeemable for rewards.

---

## Dev Setup

```bash
# 1. Install Rust stable
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update stable

# 2. Add WASM target
rustup target add wasm32-unknown-unknown

# 3. Install Stellar CLI
cargo install --locked stellar-cli --features opt

# 4. Clone and build
git clone https://github.com/YOUR_ORG/soroban-payroll.git
cd soroban-payroll
cargo build
```

---

## Running Tests

```bash
# All contracts
cargo test

# Single contract
cargo test -p payroll
cargo test -p recurring
cargo test -p remittance
```

## Linting

```bash
cargo fmt --check
cargo clippy -- -D warnings
```

---

## Wave Bounty Table

Issues tagged `wave` are eligible for Drips points. Complexity determines the point value:

| Complexity | Points | Label |
|---|---|---|
| Trivial | 100 pts | `complexity: trivial` |
| Medium | 150 pts | `complexity: medium` |
| High | 200 pts | `complexity: high` |

Browse open issues at the [Issues tab](../../issues?q=is%3Aopen+label%3Awave).

---

## PR Guidelines

1. Fork the repo and create a branch: `git checkout -b feat/your-feature`
2. Write tests for any new logic. All tests must pass.
3. Run `cargo fmt` and `cargo clippy -- -D warnings` before pushing.
4. Open a PR against `main` with a clear description of what changed and why.
5. Reference the issue number in your PR description: `Closes #N`.
6. A maintainer will review within 48 hours.

PRs that add features without tests, or that break existing tests, will not be merged.
