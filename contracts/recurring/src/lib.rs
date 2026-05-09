#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env, Symbol};

// ── Storage keys ─────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    Token,
    NextId,
    Schedule(u64),
}

// ── Types ─────────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum ScheduleStatus {
    Active,
    Paused,
    Cancelled,
}

#[contracttype]
#[derive(Clone)]
pub struct SalarySchedule {
    pub employer: Address,
    pub employee: Address,
    pub amount_per_period: i128,
    pub period_ledgers: u32,
    pub next_payment_ledger: u32,
    pub payments_made: u32,
    pub max_payments: u32, // 0 = unlimited
    pub total_paid: i128,
    pub status: ScheduleStatus,
}

// ── Events ────────────────────────────────────────────────────────────────────

const EVT_INIT: Symbol = symbol_short!("init");
const EVT_CREATED: Symbol = symbol_short!("created");
const EVT_EXECUTED: Symbol = symbol_short!("executed");
const EVT_PAUSED: Symbol = symbol_short!("paused");
const EVT_RESUMED: Symbol = symbol_short!("resumed");
const EVT_CANCELLED: Symbol = symbol_short!("cancelled");
const EVT_AMT_UPD: Symbol = symbol_short!("amt_upd");

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct RecurringContract;

#[contractimpl]
impl RecurringContract {
    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::NextId, &0u64);
        env.events().publish((EVT_INIT,), (admin, token));
    }

    /// Create a recurring salary schedule.
    /// If `max_payments > 0`, the full budget (`amount_per_period * max_payments`) is
    /// transferred from employer to the contract upfront.
    pub fn create_schedule(
        env: Env,
        employer: Address,
        employee: Address,
        amount_per_period: i128,
        period_ledgers: u32,
        max_payments: u32,
    ) -> u64 {
        employer.require_auth();
        assert!(amount_per_period > 0, "amount must be positive");
        assert!(period_ledgers > 0, "period must be positive");

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        if max_payments > 0 {
            let budget = amount_per_period * max_payments as i128;
            token::Client::new(&env, &token).transfer(
                &employer,
                &env.current_contract_address(),
                &budget,
            );
        }

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap();
        let schedule = SalarySchedule {
            employer,
            employee,
            amount_per_period,
            period_ledgers,
            next_payment_ledger: env.ledger().sequence() + period_ledgers,
            payments_made: 0,
            max_payments,
            total_paid: 0,
            status: ScheduleStatus::Active,
        };
        env.storage().persistent().set(&DataKey::Schedule(id), &schedule);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));
        env.events().publish(
            (EVT_CREATED,),
            (id, &schedule.employer, &schedule.employee, amount_per_period, max_payments),
        );
        id
    }

    /// Execute a due payment. Anyone may call this (keeper-bot friendly).
    pub fn execute_payment(env: Env, id: u64) {
        let mut s: SalarySchedule = env
            .storage()
            .persistent()
            .get(&DataKey::Schedule(id))
            .expect("schedule not found");
        assert!(s.status == ScheduleStatus::Active, "schedule not active");
        assert!(
            env.ledger().sequence() >= s.next_payment_ledger,
            "payment not due yet"
        );

        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        // For unlimited schedules, pull from employer on each execution.
        if s.max_payments == 0 {
            token::Client::new(&env, &token).transfer(
                &s.employer,
                &env.current_contract_address(),
                &s.amount_per_period,
            );
        }

        token::Client::new(&env, &token).transfer(
            &env.current_contract_address(),
            &s.employee,
            &s.amount_per_period,
        );

        s.payments_made += 1;
        s.total_paid += s.amount_per_period;
        s.next_payment_ledger += s.period_ledgers;

        if s.max_payments > 0 && s.payments_made >= s.max_payments {
            s.status = ScheduleStatus::Cancelled;
            env.events().publish((EVT_CANCELLED,), (id, s.total_paid));
        } else {
            env.events().publish((EVT_EXECUTED,), (id, s.amount_per_period, s.payments_made));
        }

        env.storage().persistent().set(&DataKey::Schedule(id), &s);
    }

    pub fn pause_schedule(env: Env, id: u64) {
        let mut s: SalarySchedule =
            env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found");
        assert!(s.status == ScheduleStatus::Active, "not active");
        s.employer.require_auth();
        s.status = ScheduleStatus::Paused;
        env.storage().persistent().set(&DataKey::Schedule(id), &s);
        env.events().publish((EVT_PAUSED,), (id,));
    }

    pub fn resume_schedule(env: Env, id: u64) {
        let mut s: SalarySchedule =
            env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found");
        assert!(s.status == ScheduleStatus::Paused, "not paused");
        s.employer.require_auth();
        s.status = ScheduleStatus::Active;
        env.storage().persistent().set(&DataKey::Schedule(id), &s);
        env.events().publish((EVT_RESUMED,), (id,));
    }

    /// Cancel a schedule. Refunds remaining pre-funded balance to employer.
    pub fn cancel_schedule(env: Env, id: u64) {
        let mut s: SalarySchedule =
            env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found");
        assert!(s.status != ScheduleStatus::Cancelled, "already cancelled");
        s.employer.require_auth();

        if s.max_payments > 0 {
            let remaining = s.amount_per_period * (s.max_payments - s.payments_made) as i128;
            if remaining > 0 {
                let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
                token::Client::new(&env, &token).transfer(
                    &env.current_contract_address(),
                    &s.employer,
                    &remaining,
                );
            }
        }

        s.status = ScheduleStatus::Cancelled;
        env.storage().persistent().set(&DataKey::Schedule(id), &s);
        env.events().publish((EVT_CANCELLED,), (id, s.total_paid));
    }

    /// Employer updates the per-period amount going forward.
    pub fn update_amount(env: Env, id: u64, new_amount: i128) {
        let mut s: SalarySchedule =
            env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found");
        assert!(s.status != ScheduleStatus::Cancelled, "cancelled");
        s.employer.require_auth();
        assert!(new_amount > 0, "amount must be positive");
        s.amount_per_period = new_amount;
        env.storage().persistent().set(&DataKey::Schedule(id), &s);
        env.events().publish((EVT_AMT_UPD,), (id, new_amount));
    }

    pub fn get_schedule(env: Env, id: u64) -> SalarySchedule {
        env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found")
    }

    pub fn is_payment_due(env: Env, id: u64) -> bool {
        let s: SalarySchedule =
            env.storage().persistent().get(&DataKey::Schedule(id)).expect("not found");
        s.status == ScheduleStatus::Active && env.ledger().sequence() >= s.next_payment_ledger
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo},
        token::{Client as TokenClient, StellarAssetClient},
        Env,
    };

    fn setup() -> (Env, RecurringContractClient<'static>, Address, Address, Address, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let employer = Address::generate(&env);
        let employee = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        StellarAssetClient::new(&env, &token_id).mint(&employer, &1_000_000);
        let contract_id = env.register(RecurringContract, ());
        let client = RecurringContractClient::new(&env, &contract_id);
        client.initialize(&admin, &token_id);
        (env, client, admin, employer, employee, token_id)
    }

    #[test]
    fn test_create_and_execute() {
        let (env, client, _admin, employer, employee, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        // pre-funded: 3 payments of 10_000
        let id = client.create_schedule(&employer, &employee, &10_000i128, &100u32, &3u32);
        assert_eq!(token.balance(&employer), 970_000);

        // advance ledger past first period
        env.ledger().set(LedgerInfo {
            sequence_number: env.ledger().sequence() + 100,
            ..env.ledger().get()
        });
        client.execute_payment(&id);
        assert_eq!(token.balance(&employee), 10_000);
    }

    #[test]
    fn test_auto_cancel_on_max() {
        let (env, client, _admin, employer, employee, _token_id) = setup();
        let id = client.create_schedule(&employer, &employee, &10_000i128, &1u32, &1u32);
        env.ledger().set(LedgerInfo {
            sequence_number: env.ledger().sequence() + 1,
            ..env.ledger().get()
        });
        client.execute_payment(&id);
        let s = client.get_schedule(&id);
        assert_eq!(s.status, ScheduleStatus::Cancelled);
    }

    #[test]
    fn test_cancel_refunds_remaining() {
        let (env, client, _admin, employer, employee, token_id) = setup();
        let token = TokenClient::new(&env, &token_id);
        let id = client.create_schedule(&employer, &employee, &10_000i128, &100u32, &3u32);
        // cancel before any payment
        client.cancel_schedule(&id);
        assert_eq!(token.balance(&employer), 1_000_000);
    }

    #[test]
    fn test_pause_resume() {
        let (_env, client, _admin, employer, employee, _token_id) = setup();
        let id = client.create_schedule(&employer, &employee, &10_000i128, &100u32, &0u32);
        client.pause_schedule(&id);
        assert_eq!(client.get_schedule(&id).status, ScheduleStatus::Paused);
        client.resume_schedule(&id);
        assert_eq!(client.get_schedule(&id).status, ScheduleStatus::Active);
    }
}
