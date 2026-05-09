now # Wave Issues — Ready to Copy-Paste into GitHub

Open each issue below in your GitHub repo. Add the listed labels before publishing.

---

## Issue 1 — Full Test Suite: Payroll Contract

**Title:** `[Test] Full test suite for Payroll contract`

**Labels:** `wave`, `testing`, `complexity: medium`

**Description:**

The Payroll contract has basic happy-path tests. This issue tracks expanding coverage to all edge cases and failure modes.

**Tasks:**
- [ ] Test `release_payment` panics when called by non-payer
- [ ] Test `release_payment` panics on already-released payment
- [ ] Test `cancel_payment` panics on already-cancelled payment
- [ ] Test `update_fee` panics when called by non-admin
- [ ] Test `batch_pay` with exactly 1 item and exactly 20 items
- [ ] Test `batch_pay` panics with 0 items
- [ ] Test fee of 0 bps (no fee deducted)
- [ ] Test fee of 10000 bps (100% fee edge case)
- [ ] Test `get_payment` panics for unknown ID

**Acceptance Criteria:**
- All new tests pass with `cargo test -p payroll`
- No existing tests are broken
- Each test has a descriptive name and a comment explaining what it verifies

**Complexity:** Medium — 150 pts

---

## Issue 2 — Full Test Suite: Recurring Contract

**Title:** `[Test] Full test suite for Recurring contract`

**Labels:** `wave`, `testing`, `complexity: medium`

**Description:**

Expand the Recurring contract test coverage beyond the existing happy-path tests.

**Tasks:**
- [ ] Test `execute_payment` panics when payment is not yet due
- [ ] Test `execute_payment` panics on paused schedule
- [ ] Test `execute_payment` panics on cancelled schedule
- [ ] Test `pause_schedule` panics when called by non-employer
- [ ] Test `resume_schedule` panics on active schedule
- [ ] Test `cancel_schedule` panics on already-cancelled schedule
- [ ] Test `update_amount` panics on cancelled schedule
- [ ] Test unlimited schedule (`max_payments = 0`) executes multiple times without pre-funding
- [ ] Test `is_payment_due` returns false before period elapses and true after

**Acceptance Criteria:**
- All new tests pass with `cargo test -p recurring`
- No existing tests are broken
- Each test has a descriptive name and a comment explaining what it verifies

**Complexity:** Medium — 150 pts

---

## Issue 3 — Full Test Suite: Remittance Contract

**Title:** `[Test] Full test suite for Remittance contract`

**Labels:** `wave`, `testing`, `complexity: medium`

**Description:**

Expand the Remittance contract test coverage beyond the existing happy-path tests.

**Tasks:**
- [ ] Test `register_corridor` panics when called by non-admin
- [ ] Test `register_corridor` panics when `min_amount > max_amount`
- [ ] Test `send` panics when amount exceeds `max_amount`
- [ ] Test `toggle_corridor` correctly toggles active → inactive → active
- [ ] Test `update_corridor_limits` updates and persists new limits
- [ ] Test `update_corridor_limits` panics when called by non-admin
- [ ] Test `get_transfer` panics for unknown ID
- [ ] Test `get_corridor` panics for unknown corridor name
- [ ] Test zero-fee corridor (fee_bps = 0): full amount reaches recipient

**Acceptance Criteria:**
- All new tests pass with `cargo test -p remittance`
- No existing tests are broken
- Each test has a descriptive name and a comment explaining what it verifies

**Complexity:** Medium — 150 pts

---

## Issue 4 — Invoice System for Payroll Contract

**Title:** `[Feature] Invoice system for Payroll contract`

**Labels:** `wave`, `enhancement`, `complexity: high`

**Description:**

Add an on-chain invoice flow to the Payroll contract. A payee can raise an invoice that the payer then approves and funds in one step.

**Tasks:**
- [ ] Add `Invoice` struct: `id`, `payee`, `payer`, `amount`, `description: Bytes`, `status: InvoiceStatus`
- [ ] Add `InvoiceStatus` enum: `Pending`, `Funded`, `Cancelled`
- [ ] Add `create_invoice(payee, payer, amount, description) -> u64` — payee creates; no funds move
- [ ] Add `fund_invoice(id)` — payer approves and funds; internally calls `create_payment`; returns payment ID
- [ ] Add `cancel_invoice(id)` — payee or payer can cancel before funding
- [ ] Add `get_invoice(id) -> Invoice`
- [ ] Emit events on all state changes
- [ ] Write tests: create, fund, cancel, double-fund panic, cancel-after-fund panic

**Acceptance Criteria:**
- All functions follow existing contract patterns (`env.storage().persistent()`, `require_auth`, events)
- `fund_invoice` correctly creates an escrowed payment via the existing `create_payment` logic
- Full test coverage for happy paths and error cases

**Complexity:** High — 200 pts

---

## Issue 5 — Keeper Bot Support for Recurring Contract

**Title:** `[Feature] Keeper bot registry for Recurring contract`

**Labels:** `wave`, `enhancement`, `complexity: high`

**Description:**

Add an on-chain keeper registry so that registered bots can be tracked and rewarded for calling `execute_payment` on due schedules.

**Tasks:**
- [ ] Add `Keeper` struct: `address`, `executions: u64`, `rewards_earned: i128`
- [ ] Add `register_keeper(keeper: Address)` — anyone can register
- [ ] Add `deregister_keeper(keeper: Address)` — keeper removes themselves
- [ ] Modify `execute_payment` to accept an optional `keeper: Option<Address>`; if provided and registered, increment `executions` and transfer a small keeper reward (configurable `keeper_reward_bps` set at `initialize`)
- [ ] Add `get_keeper(address) -> Keeper`
- [ ] Add `update_keeper_reward(bps: u32)` — admin only
- [ ] Emit events: `keeper_registered`, `keeper_rewarded`
- [ ] Write tests: register, execute with keeper reward, deregister

**Acceptance Criteria:**
- Keeper reward is taken from the payment amount (not added on top)
- Keeper reward only paid when keeper is registered
- All existing tests continue to pass

**Complexity:** High — 200 pts

---

## Issue 6 — Batch Remittance Across Multiple Corridors

**Title:** `[Feature] Batch remittance across multiple corridors`

**Labels:** `wave`, `enhancement`, `complexity: high`

**Description:**

Allow a sender to dispatch multiple remittance transfers in a single transaction, potentially across different corridors.

**Tasks:**
- [ ] Add `BatchRemittanceItem` struct: `recipient`, `corridor_name`, `send_amount`, `reference: Bytes`
- [ ] Add `batch_send(sender, items: Vec<BatchRemittanceItem>) -> Vec<u64>` — max 10 items
- [ ] Each item is validated independently (corridor active, amount in range)
- [ ] Fees and net amounts computed per-corridor
- [ ] Returns list of transfer IDs
- [ ] Emit one `batch_sent` event with the list of IDs
- [ ] Write tests: 2-corridor batch, batch with inactive corridor panics, batch exceeding 10 items panics

**Acceptance Criteria:**
- Each transfer in the batch is stored as an independent `RemittanceTransfer`
- Partial batches (some valid, some invalid) are rejected atomically — all or nothing
- All existing tests continue to pass

**Complexity:** High — 200 pts

---

## Issue 7 — Payment Expiry for Payroll Contract

**Title:** `[Feature] Payment expiry / deadline for Payroll contract`

**Labels:** `wave`, `enhancement`, `complexity: medium`

**Description:**

Allow payers to set an expiry ledger on a payment. After the expiry, anyone can trigger a refund if the payment has not been released.

**Tasks:**
- [ ] Add `expires_at: Option<u32>` field to `Payment` struct (ledger sequence number)
- [ ] Update `create_payment` to accept `expires_at: Option<u32>`
- [ ] Add `expire_payment(id)` — callable by anyone; panics if not expired or already settled; refunds gross to payer
- [ ] Update `release_payment` to panic if payment is expired
- [ ] Emit `expired` event on expiry
- [ ] Write tests: expire before release, release before expiry, release after expiry panics

**Acceptance Criteria:**
- `expires_at = None` means no expiry (existing behaviour preserved)
- Expired payments cannot be released
- Full refund (gross amount) on expiry, same as cancel

**Complexity:** Medium — 150 pts

---

## Issue 8 — Salary History Records for Recurring Contract

**Title:** `[Feature] Salary payment history for Recurring contract`

**Labels:** `wave`, `enhancement`, `complexity: medium`

**Description:**

Record each individual salary payment execution so that employers and employees can query a full payment history on-chain.

**Tasks:**
- [ ] Add `PaymentRecord` struct: `schedule_id`, `amount`, `ledger`, `payment_index: u32`
- [ ] Add storage key `History(schedule_id, payment_index)` using a tuple key
- [ ] In `execute_payment`, write a `PaymentRecord` after each successful transfer
- [ ] Add `get_payment_record(schedule_id: u64, index: u32) -> PaymentRecord`
- [ ] Add `get_payments_made(schedule_id: u64) -> u32` (convenience wrapper around `schedule.payments_made`)
- [ ] Write tests: verify record written after execute, verify index increments correctly

**Acceptance Criteria:**
- Records are immutable once written
- `get_payment_record` panics for out-of-range index
- All existing tests continue to pass

**Complexity:** Medium — 150 pts

---

## Issue 9 — Doc Comments for All Contracts

**Title:** `[Docs] Add rustdoc comments to all public types and functions`

**Labels:** `wave`, `documentation`, `complexity: trivial`

**Description:**

All public structs, enums, and `#[contractimpl]` functions across the three contracts currently lack rustdoc comments. This issue tracks adding them.

**Tasks:**
- [ ] Add `///` doc comments to every public struct and its fields in `payroll/src/lib.rs`
- [ ] Add `///` doc comments to every public struct and its fields in `recurring/src/lib.rs`
- [ ] Add `///` doc comments to every public struct and its fields in `remittance/src/lib.rs`
- [ ] Add `///` doc comments to every `#[contractimpl]` function in all three contracts
- [ ] Verify `cargo doc --no-deps --workspace` builds without warnings

**Acceptance Criteria:**
- `cargo doc --no-deps --workspace` exits 0 with no warnings
- Every public item has at least one sentence of documentation
- Doc comments describe behaviour, not just restate the name

**Complexity:** Trivial — 100 pts

---

## Issue 10 — Testnet Deploy Script with Corridor Setup

**Title:** `[DevEx] Testnet deploy script for all contracts`

**Labels:** `wave`, `devex`, `complexity: medium`

**Description:**

Add a shell script (or Stellar CLI invocation file) that deploys all three contracts to Stellar Testnet and performs initial setup, including registering a sample corridor on the Remittance contract.

**Tasks:**
- [ ] Create `scripts/deploy_testnet.sh`
- [ ] Script generates or loads a funded testnet keypair
- [ ] Deploys `payroll`, `recurring`, and `remittance` WASM to testnet using `stellar contract deploy`
- [ ] Calls `initialize` on each contract with the deployer as admin and testnet USDC as token
- [ ] Calls `register_corridor` on Remittance with a sample `US_MX` corridor (min 10 USDC, max 10000 USDC, 1.5% fee)
- [ ] Prints all deployed contract IDs to stdout
- [ ] Add `scripts/README.md` explaining prerequisites and usage
- [ ] Test the script end-to-end on Stellar Testnet

**Acceptance Criteria:**
- Script runs to completion on a clean environment with Stellar CLI installed
- All three contracts are live on testnet with correct initialization
- Contract IDs are printed and can be used for further manual testing
- `scripts/README.md` documents every step

**Complexity:** Medium — 150 pts
