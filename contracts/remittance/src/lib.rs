#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Bytes, Env, Symbol,
};

// ── Storage keys ─────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    NextId,
    Corridor(Symbol),
    Transfer(u64),
}

// ── Types ─────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct Corridor {
    pub name: Symbol,
    pub token: Address,
    pub min_amount: i128,
    pub max_amount: i128,
    pub fee_bps: u32,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum TransferStatus {
    Pending,
    Completed,
    Refunded,
}

#[contracttype]
#[derive(Clone)]
pub struct RemittanceTransfer {
    pub sender: Address,
    pub recipient: Address,
    pub send_amount: i128,
    pub fee: i128,
    pub net_amount: i128,
    pub corridor: Symbol,
    pub reference: Bytes,
    pub status: TransferStatus,
}

// ── Events ────────────────────────────────────────────────────────────────────

const EVT_INIT: Symbol = symbol_short!("init");
const EVT_CORRIDOR: Symbol = symbol_short!("corridor");
const EVT_SENT: Symbol = symbol_short!("sent");
const EVT_TOGGLED: Symbol = symbol_short!("toggled");
const EVT_LIM_UPD: Symbol = symbol_short!("lim_upd");

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct RemittanceContract;

#[contractimpl]
impl RemittanceContract {
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextId, &0u64);
        env.events().publish((EVT_INIT,), (admin,));
    }

    /// Admin registers a new payment corridor.
    pub fn register_corridor(
        env: Env,
        name: Symbol,
        token: Address,
        min_amount: i128,
        max_amount: i128,
        fee_bps: u32,
    ) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        assert!(min_amount > 0 && max_amount >= min_amount, "invalid limits");
        let corridor = Corridor { name: name.clone(), token, min_amount, max_amount, fee_bps, active: true };
        env.storage().persistent().set(&DataKey::Corridor(name.clone()), &corridor);
        env.events().publish((EVT_CORRIDOR,), (name, fee_bps));
    }

    /// Send a cross-border transfer through a corridor.
    /// Fee goes to admin treasury; net goes directly to recipient.
    pub fn send(
        env: Env,
        sender: Address,
        recipient: Address,
        corridor_name: Symbol,
        send_amount: i128,
        reference: Bytes,
    ) -> u64 {
        sender.require_auth();
        let corridor: Corridor = env
            .storage()
            .persistent()
            .get(&DataKey::Corridor(corridor_name.clone()))
            .expect("corridor not found");
        assert!(corridor.active, "corridor inactive");
        assert!(
            send_amount >= corridor.min_amount && send_amount <= corridor.max_amount,
            "amount out of range"
        );

        let fee = send_amount * corridor.fee_bps as i128 / 10_000;
        let net = send_amount - fee;
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        let client = token::Client::new(&env, &corridor.token);

        client.transfer(&sender, &recipient, &net);
        if fee > 0 {
            client.transfer(&sender, &admin, &fee);
        }

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap();
        let transfer = RemittanceTransfer {
            sender,
            recipient,
            send_amount,
            fee,
            net_amount: net,
            corridor: corridor_name.clone(),
            reference,
            status: TransferStatus::Completed,
        };
        env.storage().persistent().set(&DataKey::Transfer(id), &transfer);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        env.events().publish((EVT_SENT,), (id, corridor_name, send_amount, fee, net));
        id
    }

    /// Admin toggles a corridor active/inactive.
    pub fn toggle_corridor(env: Env, name: Symbol) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let mut corridor: Corridor = env
            .storage()
            .persistent()
            .get(&DataKey::Corridor(name.clone()))
            .expect("corridor not found");
        corridor.active = !corridor.active;
        env.storage().persistent().set(&DataKey::Corridor(name.clone()), &corridor);
        env.events().publish((EVT_TOGGLED,), (name, corridor.active));
    }

    /// Admin updates min/max limits for a corridor.
    pub fn update_corridor_limits(env: Env, name: Symbol, min_amount: i128, max_amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        assert!(min_amount > 0 && max_amount >= min_amount, "invalid limits");
        let mut corridor: Corridor = env
            .storage()
            .persistent()
            .get(&DataKey::Corridor(name.clone()))
            .expect("corridor not found");
        corridor.min_amount = min_amount;
        corridor.max_amount = max_amount;
        env.storage().persistent().set(&DataKey::Corridor(name.clone()), &corridor);
        env.events().publish((EVT_LIM_UPD,), (name, min_amount, max_amount));
    }

    pub fn get_transfer(env: Env, id: u64) -> RemittanceTransfer {
        env.storage().persistent().get(&DataKey::Transfer(id)).expect("transfer not found")
    }

    pub fn get_corridor(env: Env, name: Symbol) -> Corridor {
        env.storage().persistent().get(&DataKey::Corridor(name)).expect("corridor not found")
    }

    /// Returns (fee, net_amount) for a given corridor and send_amount.
    pub fn quote_fee(env: Env, corridor_name: Symbol, send_amount: i128) -> (i128, i128) {
        let corridor: Corridor = env
            .storage()
            .persistent()
            .get(&DataKey::Corridor(corridor_name))
            .expect("corridor not found");
        let fee = send_amount * corridor.fee_bps as i128 / 10_000;
        (fee, send_amount - fee)
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        symbol_short,
        testutils::Address as _,
        token::{Client as TokenClient, StellarAssetClient},
        Bytes, Env,
    };

    fn setup() -> (Env, RemittanceContractClient<'static>, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        StellarAssetClient::new(&env, &token_id).mint(&sender, &1_000_000);
        let contract_id = env.register(RemittanceContract, ());
        let client = RemittanceContractClient::new(&env, &contract_id);
        client.initialize(&admin);
        (env, client, admin, sender, recipient, token_id)
    }

    #[test]
    fn test_send_through_corridor() {
        let (env, client, _admin, sender, recipient, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        let corridor = symbol_short!("US_MX");
        client.register_corridor(&corridor, &token_id, &1_000i128, &500_000i128, &200u32); // 2%
        let reference = Bytes::from_array(&env, &[1u8; 4]);
        let id = client.send(&sender, &recipient, &corridor, &100_000i128, &reference);
        assert_eq!(token.balance(&recipient), 98_000); // 100_000 - 2%
        let t = client.get_transfer(&id);
        assert_eq!(t.fee, 2_000);
        assert_eq!(t.net_amount, 98_000);
    }

    #[test]
    fn test_quote_fee() {
        let (_env, client, _admin, _sender, _recipient, token_id) = setup();
        let corridor = symbol_short!("EU_NG");
        client.register_corridor(&corridor, &token_id, &500i128, &1_000_000i128, &150u32); // 1.5%
        let (fee, net) = client.quote_fee(&corridor, &10_000i128);
        assert_eq!(fee, 150);
        assert_eq!(net, 9_850);
    }

    #[test]
    #[should_panic(expected = "corridor inactive")]
    fn test_inactive_corridor_rejected() {
        let (env, client, _admin, sender, recipient, token_id) = setup();
        let corridor = symbol_short!("US_MX");
        client.register_corridor(&corridor, &token_id, &1_000i128, &500_000i128, &200u32);
        client.toggle_corridor(&corridor);
        let reference = Bytes::from_array(&env, &[1u8; 4]);
        client.send(&sender, &recipient, &corridor, &10_000i128, &reference);
    }

    #[test]
    #[should_panic(expected = "amount out of range")]
    fn test_amount_below_min_rejected() {
        let (env, client, _admin, sender, recipient, token_id) = setup();
        let corridor = symbol_short!("US_MX");
        client.register_corridor(&corridor, &token_id, &5_000i128, &500_000i128, &200u32);
        let reference = Bytes::from_array(&env, &[1u8; 4]);
        client.send(&sender, &recipient, &corridor, &100i128, &reference);
    }
}
