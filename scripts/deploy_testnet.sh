#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NETWORK="${NETWORK:-testnet}"
SOURCE="${SOURCE:-soroban-payroll-deployer}"
USDC_ASSET="${USDC_ASSET:-USDC:GCYEIQEWOCTTSA72VPZ6LYIZIK4W4KNGJR72UADIXUXG45VDFRVCQTYE}"
USDC_CONTRACT_ID="${USDC_CONTRACT_ID:-}"
PAYROLL_FEE_BPS="${PAYROLL_FEE_BPS:-100}"
CORRIDOR_NAME="${CORRIDOR_NAME:-US_MX}"
CORRIDOR_MIN_AMOUNT="${CORRIDOR_MIN_AMOUNT:-100000000}"
CORRIDOR_MAX_AMOUNT="${CORRIDOR_MAX_AMOUNT:-100000000000}"
CORRIDOR_FEE_BPS="${CORRIDOR_FEE_BPS:-150}"

require_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Missing required command: $1" >&2
    exit 1
  fi
}

contract_wasm() {
  local package="$1"
  local wasm_path="$ROOT_DIR/target/wasm32-unknown-unknown/release/${package}.wasm"
  if [[ ! -f "$wasm_path" ]]; then
    echo "Expected WASM artifact not found: $wasm_path" >&2
    exit 1
  fi
  printf '%s\n' "$wasm_path"
}

ensure_source_identity() {
  if stellar keys public-key "$SOURCE" >/dev/null 2>&1; then
    echo "Using existing Stellar CLI identity: $SOURCE"
    stellar keys fund "$SOURCE" --network "$NETWORK" >/dev/null || true
    return
  fi

  echo "Generating and funding Stellar CLI identity: $SOURCE"
  stellar keys generate "$SOURCE" --network "$NETWORK" --fund >/dev/null
}

deploy_contract() {
  local package="$1"
  local wasm_path
  wasm_path="$(contract_wasm "$package")"

  echo "Deploying $package..." >&2
  stellar contract deploy \
    --source "$SOURCE" \
    --network "$NETWORK" \
    --wasm "$wasm_path"
}

invoke_contract() {
  local contract_id="$1"
  shift

  stellar contract invoke \
    --id "$contract_id" \
    --source "$SOURCE" \
    --network "$NETWORK" \
    -- "$@"
}

resolve_usdc_contract() {
  if [[ -n "$USDC_CONTRACT_ID" ]]; then
    printf '%s\n' "$USDC_CONTRACT_ID"
    return
  fi

  stellar contract asset deploy \
    --source "$SOURCE" \
    --network "$NETWORK" \
    --asset "$USDC_ASSET" >/dev/null || true

  stellar contract id asset --network "$NETWORK" --asset "$USDC_ASSET"
}

require_cmd cargo
require_cmd stellar

cd "$ROOT_DIR"

ensure_source_identity
DEPLOYER_ADDRESS="$(stellar keys public-key "$SOURCE")"

echo "Building all contracts for wasm32-unknown-unknown..."
cargo build --target wasm32-unknown-unknown --release

echo "Resolving USDC Stellar Asset Contract for $USDC_ASSET..."
USDC_CONTRACT_ID="$(resolve_usdc_contract)"

PAYROLL_ID="$(deploy_contract payroll)"
RECURRING_ID="$(deploy_contract recurring)"
REMITTANCE_ID="$(deploy_contract remittance)"

echo "Initializing payroll..."
invoke_contract "$PAYROLL_ID" initialize \
  --admin "$DEPLOYER_ADDRESS" \
  --token "$USDC_CONTRACT_ID" \
  --fee_bps "$PAYROLL_FEE_BPS" >/dev/null

echo "Initializing recurring..."
invoke_contract "$RECURRING_ID" initialize \
  --admin "$DEPLOYER_ADDRESS" \
  --token "$USDC_CONTRACT_ID" >/dev/null

echo "Initializing remittance..."
invoke_contract "$REMITTANCE_ID" initialize \
  --admin "$DEPLOYER_ADDRESS" >/dev/null

echo "Registering $CORRIDOR_NAME remittance corridor..."
invoke_contract "$REMITTANCE_ID" register_corridor \
  --name "$CORRIDOR_NAME" \
  --token "$USDC_CONTRACT_ID" \
  --min_amount "$CORRIDOR_MIN_AMOUNT" \
  --max_amount "$CORRIDOR_MAX_AMOUNT" \
  --fee_bps "$CORRIDOR_FEE_BPS" >/dev/null

cat <<EOF

Deployment complete.

Network: $NETWORK
Source identity: $SOURCE
Admin address: $DEPLOYER_ADDRESS
USDC asset: $USDC_ASSET
USDC contract: $USDC_CONTRACT_ID

Payroll contract: $PAYROLL_ID
Recurring contract: $RECURRING_ID
Remittance contract: $REMITTANCE_ID

Sample corridor:
  name: $CORRIDOR_NAME
  min_amount: $CORRIDOR_MIN_AMOUNT
  max_amount: $CORRIDOR_MAX_AMOUNT
  fee_bps: $CORRIDOR_FEE_BPS
EOF
