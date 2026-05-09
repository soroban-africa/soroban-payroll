#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env, Symbol, Vec,
};

// ── Storage keys ────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    Token,
    FeeBps,
    NextId,
    Payment(u64),
}

// ── Types ────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum PaymentStatus {
    Pending,
    Released,
    Cancelled,
}

#[contracttype]
#[derive(Clone)]
pub struct Payment {
    pub payer: Address,
    pub payee: Address,
    pub amount: i128,   // gross (includes fee)
    pub fee: i128,
    pub status: PaymentStatus,
}

#[contracttype]
#[derive(Clone)]
pub struct BatchItem {
    pub payee: Address,
    pub amount: i128,
}

// ── Events ───────────────────────────────────────────────────────────────────

const EVT_INIT: Symbol = symbol_short!("init");
const EVT_CREATED: Symbol = symbol_short!("created");
const EVT_RELEASED: Symbol = symbol_short!("released");
const EVT_CANCELLED: Symbol = symbol_short!("cancelled");
const EVT_FEE_UPD: Symbol = symbol_short!("fee_upd");

// ── Contract ─────────────────────────────────────────────────────────────────

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    /// One-time initialisation. Sets admin, token, and fee in basis points.
    pub fn initialize(env: Env, admin: Address, token: Address, fee_bps: u32) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::FeeBps, &fee_bps);
        env.storage().instance().set(&DataKey::NextId, &0u64);
        env.events().publish((EVT_INIT,), (admin, token, fee_bps));
    }

    /// Create a payment escrow. Caller transfers `amount` (gross) to the contract.
    /// Fee is deducted from `amount`; net = amount - fee.
    pub fn create_payment(env: Env, payer: Address, payee: Address, amount: i128) -> u64 {
        payer.require_auth();
        assert!(amount > 0, "amount must be positive");

        let fee_bps: u32 = env.storage().instance().get(&DataKey::FeeBps).unwrap();
        let fee = amount * fee_bps as i128 / 10_000;
        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        token::Client::new(&env, &token).transfer(&payer, &env.current_contract_address(), &amount);

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap();
        let payment = Payment { payer, payee, amount, fee, status: PaymentStatus::Pending };
        env.storage().persistent().set(&DataKey::Payment(id), &payment);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        env.events().publish((EVT_CREATED,), (id, &payment.payer, &payment.payee, amount, fee));
        id
    }

    /// Release a pending payment. Net goes to payee, fee goes to admin.
    pub fn release_payment(env: Env, id: u64) {
        let mut payment: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .expect("payment not found");
        assert!(payment.status == PaymentStatus::Pending, "not pending");
        payment.payer.require_auth();

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        let client = token::Client::new(&env, &token);
        let net = payment.amount - payment.fee;
        client.transfer(&env.current_contract_address(), &payment.payee, &net);
        if payment.fee > 0 {
            client.transfer(&env.current_contract_address(), &admin, &payment.fee);
        }

        payment.status = PaymentStatus::Released;
        env.storage().persistent().set(&DataKey::Payment(id), &payment);
        env.events().publish((EVT_RELEASED,), (id, net, payment.fee));
    }

    /// Cancel a pending payment. Full gross amount refunded to payer.
    pub fn cancel_payment(env: Env, id: u64) {
        let mut payment: Payment = env
            .storage()
            .persistent()
            .get(&DataKey::Payment(id))
            .expect("payment not found");
        assert!(payment.status == PaymentStatus::Pending, "not pending");
        payment.payer.require_auth();

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &payment.payer,
            &payment.amount,
        );

        payment.status = PaymentStatus::Cancelled;
        env.storage().persistent().set(&DataKey::Payment(id), &payment);
        env.events().publish((EVT_CANCELLED,), (id, payment.amount));
    }

    /// Batch pay up to 20 payees in one call. Each item is a separate gross transfer.
    /// Returns the list of created payment IDs.
    pub fn batch_pay(env: Env, payer: Address, items: Vec<BatchItem>) -> Vec<u64> {
        payer.require_auth();
        assert!(!items.is_empty() && items.len() <= 20, "1-20 items required");

        let fee_bps: u32 = env.storage().instance().get(&DataKey::FeeBps).unwrap();
        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        let client = token::Client::new(&env, &token);
        let mut ids: Vec<u64> = Vec::new(&env);

        for item in items.iter() {
            assert!(item.amount > 0, "amount must be positive");
            let fee = item.amount * fee_bps as i128 / 10_000;
            let net = item.amount - fee;

            client.transfer(&payer, &item.payee, &net);
            if fee > 0 {
                client.transfer(&payer, &admin, &fee);
            }

            let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap();
            let payment = Payment {
                payer: payer.clone(),
                payee: item.payee.clone(),
                amount: item.amount,
                fee,
                status: PaymentStatus::Released,
            };
            env.storage().persistent().set(&DataKey::Payment(id), &payment);
            env.storage().instance().set(&DataKey::NextId, &(id + 1));
            env.events().publish((EVT_RELEASED,), (id, net, fee));
            ids.push_back(id);
        }
        ids
    }

    /// Admin-only: update the protocol fee in basis points.
    pub fn update_fee(env: Env, fee_bps: u32) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.storage().instance().set(&DataKey::FeeBps, &fee_bps);
        env.events().publish((EVT_FEE_UPD,), (fee_bps,));
    }

    pub fn get_payment(env: Env, id: u64) -> Payment {
        env.storage().persistent().get(&DataKey::Payment(id)).expect("payment not found")
    }

    pub fn get_fee_bps(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::FeeBps).unwrap()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger},
        token::{Client as TokenClient, StellarAssetClient},
        Env, Vec,
    };

    fn setup() -> (Env, PayrollContractClient<'static>, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let payer = Address::generate(&env);
        let payee = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        StellarAssetClient::new(&env, &token_id).mint(&payer, &1_000_000);
        let contract_id = env.register(PayrollContract, ());
        let client = PayrollContractClient::new(&env, &contract_id);
        client.initialize(&admin, &token_id, &100u32); // 1% fee
        (env, client, admin, payer, payee, token_id)
    }

    #[test]
    fn test_create_and_release() {
        let (env, client, _admin, payer, payee, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        let id = client.create_payment(&payer, &payee, &10_000);
        assert_eq!(token.balance(&payer), 990_000);
        client.release_payment(&id);
        assert_eq!(token.balance(&payee), 9_900); // net after 1% fee
    }

    #[test]
    fn test_cancel_refunds_gross() {
        let (env, client, _admin, payer, payee, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        let id = client.create_payment(&payer, &payee, &10_000);
        client.cancel_payment(&id);
        assert_eq!(token.balance(&payer), 1_000_000);
    }

    #[test]
    fn test_batch_pay() {
        let (env, client, _admin, payer, payee, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        let payee2 = Address::generate(&env);
        let items = Vec::from_array(
            &env,
            [
                BatchItem { payee: payee.clone(), amount: 5_000 },
                BatchItem { payee: payee2.clone(), amount: 5_000 },
            ],
        );
        client.batch_pay(&payer, &items);
        assert_eq!(token.balance(&payee), 4_950);
        assert_eq!(token.balance(&payee2), 4_950);
    }

    #[test]
    #[should_panic(expected = "1-20 items required")]
    fn test_batch_too_many() {
        let (env, client, _admin, payer, payee, _token_id) = setup();
        let mut items = Vec::new(&env);
        for _ in 0..21 {
            items.push_back(BatchItem { payee: payee.clone(), amount: 100 });
        }
        client.batch_pay(&payer, &items);
    }
}
