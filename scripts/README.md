# Testnet deployment

`deploy_testnet.sh` builds the workspace contracts, deploys them to Stellar testnet,
initializes each contract, and registers the default remittance corridor.

## Prerequisites

- Rust with the `wasm32-unknown-unknown` target installed
- Stellar CLI installed and available as `stellar`
- Network access to Stellar testnet

The script creates a funded Stellar CLI identity named
`soroban-payroll-deployer` if it does not already exist.

## Usage

Run from the repository root:

```bash
./scripts/deploy_testnet.sh
```

The script prints the deployed contract IDs for:

- Payroll
- Recurring payments
- Remittance
- USDC Stellar Asset Contract

## Configuration

The defaults are suitable for testnet, but every value can be overridden with an
environment variable:

| Variable | Default | Description |
| --- | --- | --- |
| `NETWORK` | `testnet` | Stellar CLI network name |
| `SOURCE` | `soroban-payroll-deployer` | Stellar CLI identity used to deploy and initialize |
| `USDC_ASSET` | `USDC:GCYEIQEWOCTTSA72VPZ6LYIZIK4W4KNGJR72UADIXUXG45VDFRVCQTYE` | Testnet USDC asset used to resolve the SAC ID |
| `USDC_CONTRACT_ID` | empty | Existing token contract ID. When set, asset deployment and ID lookup are skipped |
| `PAYROLL_FEE_BPS` | `100` | Payroll fee in basis points |
| `CORRIDOR_NAME` | `US_MX` | Remittance corridor symbol |
| `CORRIDOR_MIN_AMOUNT` | `100000000` | Minimum amount in 7-decimal token units, equal to 10 USDC |
| `CORRIDOR_MAX_AMOUNT` | `100000000000` | Maximum amount in 7-decimal token units, equal to 10000 USDC |
| `CORRIDOR_FEE_BPS` | `150` | Corridor fee in basis points, equal to 1.5% |

Example with an existing USDC contract:

```bash
USDC_CONTRACT_ID=CBIEL... ./scripts/deploy_testnet.sh
```

## Deployment steps

1. Check that `cargo` and `stellar` are installed.
2. Generate and fund the deployer identity if needed.
3. Build all contracts for `wasm32-unknown-unknown`.
4. Resolve or deploy the USDC Stellar Asset Contract.
5. Deploy `payroll`, `recurring`, and `remittance`.
6. Initialize the contracts with the deployer as admin.
7. Register the `US_MX` remittance corridor with a 10 USDC minimum, 10000 USDC maximum, and 1.5% fee.
