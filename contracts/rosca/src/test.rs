//! Controlled-time native fixtures. The token is a test double at the reviewed
//! Testnet SAC address; these cases do not establish live SAC/network behavior.
use super::*;
use soroban_sdk::{
    contract, contractimpl, contracttype,
    testutils::{Address as _, Ledger as _},
    xdr::ToXdr,
    Bytes, MuxedAddress,
};

#[contract]
pub struct TestToken;

#[contracttype]
#[derive(Clone)]
enum TokenKey {
    Balance(Address),
    FailAfterDebit,
}

#[contractimpl]
impl TestToken {
    pub fn decimals(_env: Env) -> u32 {
        7
    }
    pub fn balance(env: Env, owner: Address) -> i128 {
        env.storage()
            .instance()
            .get(&TokenKey::Balance(owner))
            .unwrap_or(0)
    }
    pub fn mint(env: Env, owner: Address, amount: i128) {
        let balance = Self::balance(env.clone(), owner.clone());
        env.storage()
            .instance()
            .set(&TokenKey::Balance(owner), &(balance + amount));
    }
    pub fn fail_after_debit(env: Env, enabled: bool) {
        env.storage()
            .instance()
            .set(&TokenKey::FailAfterDebit, &enabled);
    }
    pub fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        from.require_auth();
        let to = to.address();
        assert!(amount > 0);
        let before = Self::balance(env.clone(), from.clone());
        assert!(before >= amount);
        env.storage()
            .instance()
            .set(&TokenKey::Balance(from), &(before - amount));
        assert!(!env
            .storage()
            .instance()
            .get::<_, bool>(&TokenKey::FailAfterDebit)
            .unwrap_or(false));
        let recipient = Self::balance(env.clone(), to.clone());
        env.storage()
            .instance()
            .set(&TokenKey::Balance(to), &(recipient + amount));
    }
}

pub(crate) const UNIT: i128 = 10_000_000;
pub(crate) struct Fixture {
    pub env: Env,
    pub contract: Address,
    pub token: Address,
    pub vault: Address,
    pub loans: Address,
    pub operator: Address,
    pub assessor: Address,
    pub guardian: Address,
    pub circle: BytesN<32>,
}

impl Fixture {
    pub fn new() -> Self {
        extern crate std;
        Self::new_config(
            6,
            CalendarDate {
                year: 2026,
                month: 11,
                day: 1,
            },
            std::env::var_os("ROSCA_TEST_RELEASE_WASM").is_some(),
        )
    }
    pub fn new_config(duration: u32, cohort: CalendarDate, wasm: bool) -> Self {
        Self::new_config_with_payout(duration, cohort, wasm, 180 * UNIT)
    }
    pub fn new_config_with_payout(
        duration: u32,
        cohort: CalendarDate,
        wasm: bool,
        payout_amount: i128,
    ) -> Self {
        extern crate std;
        let wasm = wasm || std::env::var_os("ROSCA_TEST_RELEASE_WASM").is_some();
        let env = Env::default();
        env.mock_all_auths();
        let network = env
            .crypto()
            .sha256(&Bytes::from_slice(
                &env,
                b"Test SDF Network ; September 2015",
            ))
            .to_bytes();
        env.ledger().set_network_id(network.to_array());
        env.ledger()
            .set_timestamp(calendar::timestamp(&cohort).unwrap());
        let issuer = Address::from_str(
            &env,
            "GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5",
        );
        let mut asset_xdr = Bytes::from_slice(&env, &[0, 0, 0, 1, b'U', b'S', b'D', b'C']);
        asset_xdr.append(&issuer.to_xdr(&env).slice(8..));
        let token = env
            .deployer()
            .with_stellar_asset(asset_xdr)
            .deployed_address();
        env.register_at(&token, TestToken, ());
        let operator = Address::generate(&env);
        let assessor = Address::generate(&env);
        let guardian = Address::generate(&env);
        let contract = Address::generate(&env);
        let vault = if wasm {
            extern crate std;
            let bytes = std::fs::read(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../target/wasm32v1-none/release/rosca_reserve.wasm"
            ))
            .unwrap();
            assert!(bytes.len() <= 131072);
            env.register(bytes.as_slice(), (contract.clone(), token.clone()))
        } else {
            env.register(
                rosca_reserve::ReserveContract,
                (contract.clone(), token.clone()),
            )
        };
        let loans = if wasm {
            let bytes = std::fs::read(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../target/wasm32v1-none/release/rosca_loans.wasm"
            ))
            .unwrap();
            assert!(bytes.len() <= 131072);
            env.register(bytes.as_slice(), (contract.clone(),))
        } else {
            env.register(rosca_loans::LoanManager, (contract.clone(),))
        };
        let args = (
            operator.clone(),
            assessor.clone(),
            guardian.clone(),
            token.clone(),
            vault.clone(),
            loans.clone(),
        );
        if wasm {
            extern crate std;
            let bytes = std::fs::read(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../target/wasm32v1-none/release/rosca.wasm"
            ))
            .unwrap();
            assert!(bytes.len() <= 131072);
            env.register_at(&contract, bytes.as_slice(), args);
        } else {
            env.register_at(&contract, RoscaContract, args);
        }
        let circle = BytesN::from_array(&env, &[1; 32]);
        RoscaContractClient::new(&env, &contract).create_circle(
            &circle,
            &CircleRequest {
                duration_months: duration,
                payout_amount,
                cohort,
            },
        );
        TestTokenClient::new(&env, &token).mint(&operator, &(1_000_000 * UNIT));
        Self {
            env,
            contract,
            token,
            vault,
            loans,
            operator,
            assessor,
            guardian,
            circle,
        }
    }
    pub fn client(&self) -> RoscaContractClient<'_> {
        RoscaContractClient::new(&self.env, &self.contract)
    }
    pub fn id(&self, byte: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[byte; 32])
    }
    pub fn join(&self, slot: u32, byte: u8) -> (Address, BytesN<32>) {
        self.join_circle(self.circle.clone(), slot, byte)
    }
    pub fn join_circle(&self, circle_id: BytesN<32>, slot: u32, byte: u8) -> (Address, BytesN<32>) {
        self.join_observed(circle_id, slot, byte, |_, _, _, _, _| {})
    }
    pub fn join_observed(
        &self,
        circle_id: BytesN<32>,
        slot: u32,
        byte: u8,
        mut observe: impl FnMut(&str, &Address, &str, Val, Val),
    ) -> (Address, BytesN<32>) {
        let member = Address::generate(&self.env);
        observe(
            "fixture_member_created",
            &member,
            "Address",
            Val::VOID.into(),
            member.clone().into_val(&self.env),
        );
        if slot == 1 {
            // This fixture explicitly starts slot 1 with two prior completions.
            self.env.as_contract(&self.contract, || {
                let mut profile = enrollment::profile(&self.env, member.clone()).unwrap();
                profile.completed_circles = 2;
                enrollment::save_profile(&self.env, &profile).unwrap();
            });
            observe(
                "fixture_prior_completions",
                &member,
                "u32",
                Val::VOID.into(),
                2u32.into_val(&self.env),
            );
        }
        let now = self.env.ledger().timestamp();
        let request = AssessmentRequest {
            member: member.clone(),
            version: 1,
            monthly_capacity: 10_000 * UNIT,
            status: EligibilityStatus::Eligible,
            evidence: EvidenceCategory::Bank,
            policy_version: 1,
            audit_reference: None,
            issued_at: now,
            expires_at: now + 90 * 86_400,
        };
        let assessment = self.client().submit_assessment(&request);
        observe(
            "submit_assessment",
            &self.assessor,
            "AssessmentRecord",
            request.into_val(&self.env),
            assessment.into_val(&self.env),
        );
        TestTokenClient::new(&self.env, &self.token).mint(&member, &(1_000_000 * UNIT));
        observe(
            "fixture_mint",
            &member,
            "()",
            (member.clone(), 1_000_000 * UNIT).into_val(&self.env),
            Val::VOID.into(),
        );
        let id = self.id(byte);
        let request = JoinRequest {
            circle_id,
            member: member.clone(),
            slot,
            accept_binding: false,
        };
        let enrollment = self.client().join(&id, &request);
        observe(
            "join",
            &member,
            "Enrollment",
            (id.clone(), request).into_val(&self.env),
            enrollment.into_val(&self.env),
        );
        (member, id)
    }
    pub fn viable(&self) -> BytesN<32> {
        let (_, id) = self.join(2, 2);
        self.join(3, 3);
        self.join(4, 4);
        self.join(5, 5);
        id
    }
    pub fn time(&self, timestamp: u64) {
        self.env.ledger().set_timestamp(timestamp);
    }
    pub fn ready_refunds(&self, deadline: u64) {
        for _ in 0..1000 {
            let b = self.client().discover_refunds(&deadline, &4);
            if b.stage == RefundDiscoveryStage::Complete {
                self.client()
                    .fund_refunds(&RefundBatchKey::Normal(deadline));
                return;
            }
        }
        panic!("refund discovery did not finish");
    }
    pub fn dates(&self) -> CircleCalendar {
        self.client().circle(&self.circle).calendar
    }
    pub fn balance(&self, owner: &Address) -> i128 {
        TestTokenClient::new(&self.env, &self.token).balance(owner)
    }
}

#[test]
fn partial_payment_retry_and_component_reconciliation() {
    let f = Fixture::new();
    let (member, enrollment) = f.join(2, 2);
    let start = f.balance(&member);
    let receipt = f
        .client()
        .pay_installment(&f.id(20), &enrollment, &1, &(16_500_0000));
    assert_eq!(receipt.principal, 15 * UNIT);
    assert_eq!(receipt.service_fee, 1_500_0000);
    assert_eq!(
        f.client()
            .pay_installment(&f.id(20), &enrollment, &1, &(16_500_0000)),
        receipt
    );
    assert_eq!(f.balance(&member), start - 16_500_0000);
    assert_eq!(
        f.client()
            .try_pay_installment(&f.id(20), &enrollment, &1, &UNIT),
        Err(Ok(Error::PaymentConflict))
    );
    assert!(!f.client().obligation(&enrollment, &1).deadline_cleared);
    assert_eq!(f.client().member_profile(&member).unpaid_deadlines.len(), 6);
    f.client().contribute(&enrollment, &1);
    let obligation = f.client().obligation(&enrollment, &1);
    assert_eq!(obligation.principal_paid, 30 * UNIT);
    assert_eq!(obligation.service_fee_paid, 3 * UNIT);
    assert_eq!(obligation.remaining().unwrap(), 0);
    assert_eq!(f.client().member_profile(&member).unpaid_deadlines.len(), 5);
    assert_eq!(f.client().accounting().refund_reserved_cash, 33 * UNIT);
}

#[test]
fn split_atomic_payments_have_the_same_cumulative_components() {
    let f = Fixture::new();
    let (_, first) = f.join(2, 2);
    let mut a = f.client().obligation(&first, &1);
    a.principal_due = 7;
    a.service_fee_due = 3;
    let mut b = a.clone();
    for _ in 0..9 {
        a.allocate(1).unwrap();
    }
    b.allocate(9).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.principal_paid, 6);
    assert_eq!(a.service_fee_paid, 3);
    a.allocate(1).unwrap();
    b.allocate(1).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.remaining().unwrap(), 0);
}

#[test]
fn partial_escrow_exits_refund_fees_while_enrollment_is_paused() {
    let f = Fixture::new();
    let (member, enrollment) = f.join(2, 2);
    let before = f.balance(&member);
    f.client()
        .pay_installment(&f.id(21), &enrollment, &4, &(11 * UNIT));
    f.client().pause_enrollment();
    f.time(f.client().enrollment(&enrollment).exit_deadline);
    f.client().exit_enrollment(&enrollment);
    assert_eq!(f.client().member_profile(&member).unpaid_deadlines.len(), 0);
    let settled = f.client().claim_enrollment_refund(&enrollment);
    assert_eq!(settled.amount, 11 * UNIT);
    assert_eq!(f.balance(&member), before);
    assert_eq!(f.client().claim_enrollment_refund(&enrollment), settled);
    assert_eq!(f.client().accounting().controlled_cash, 0);
}

#[test]
fn activation_releases_partial_cash_and_retains_original_period() {
    let f = Fixture::new();
    let id = f.viable();
    f.client().pay_installment(&f.id(22), &id, &5, &(11 * UNIT));
    f.time(f.dates().join_cutoff);
    let activation = f.client().activate_circle(&f.circle);
    assert_eq!(activation.released_member_cash, 11 * UNIT);
    assert_eq!(f.client().accounting().refund_reserved_cash, 0);
    assert_eq!(f.client().accounting().payout_cash, 10 * UNIT);
    assert_eq!(f.client().accounting().pool_cash, UNIT);
    let original = f.client().obligation(&id, &5);
    assert_eq!(original.principal_paid, 10 * UNIT);
    assert_eq!(original.escrow_principal, 0);
    assert_eq!(f.client().obligation(&id, &1).principal_paid, 0);
    assert_eq!(f.client().activate_circle(&f.circle), activation);
    f.client().contribute(&id, &5);
    assert_eq!(f.client().accounting().payout_cash, 30 * UNIT);
    assert_eq!(f.client().accounting().pool_cash, 3 * UNIT);
}

#[test]
fn deadline_equality_is_on_time_and_partial_balance_remains_due() {
    let f = Fixture::new();
    let id = f.viable();
    let deadline = f.dates().rounds.get(0).unwrap().contribution_deadline;
    f.time(deadline);
    f.client().pay_installment(&f.id(23), &id, &1, &(11 * UNIT));
    assert_eq!(
        f.client().obligation(&id, &1).remaining().unwrap(),
        22 * UNIT
    );
    f.time(deadline + 1);
    assert_eq!(
        f.client().try_pay_installment(&f.id(24), &id, &2, &UNIT),
        Err(Ok(Error::DeadlineProcessingRequired))
    );
}

#[test]
fn full_prepayment_completion_counts_once_without_releasing_capacity() {
    let f = Fixture::new();
    let id = f.viable();
    for period in 1..=6 {
        f.client().contribute(&id, &period);
    }
    let member = f.client().enrollment(&id).request.member;
    let reserved = f.client().member_profile(&member).months;
    f.time(f.dates().join_cutoff);
    f.client().activate_circle(&f.circle);
    f.client().complete_enrollment(&id);
    f.client().complete_enrollment(&id);
    assert_eq!(f.client().member_profile(&member).completed_circles, 1);
    assert_eq!(f.client().member_profile(&member).months, reserved);
}

#[test]
fn delayed_underfilled_cancellation_preserves_partial_refund() {
    let f = Fixture::new();
    let (_, id) = f.join(2, 2);
    f.client().pay_installment(&f.id(25), &id, &1, &(11 * UNIT));
    f.time(f.dates().rounds.get(0).unwrap().payout_at + 10);
    assert_eq!(
        f.client().try_activate_circle(&f.circle),
        Err(Ok(Error::CircleUnderfilled))
    );
    assert_eq!(
        f.client().try_pay_installment(&f.id(26), &id, &1, &UNIT),
        Err(Ok(Error::CircleUnderfilled))
    );
    f.client().cancel_underfilled(&f.circle, &f.operator);
    assert_eq!(f.client().claim_enrollment_refund(&id).amount, 11 * UNIT);
}

#[test]
fn late_payment_orders_installments_before_charges_and_keeps_retry_identity() {
    let f = Fixture::new();
    let id = f.viable();
    let second = f.dates().rounds.get(1).unwrap();
    f.time(second.contribution_deadline + 1);
    let value = f.client().pay_arrears(&f.id(30), &id, &(34 * UNIT));
    assert_eq!(value.installments.get(1), Some(33 * UNIT));
    assert_eq!(value.installments.get(2), Some(UNIT));
    assert_eq!(value.charges, 0);
    let obligation = f.client().obligation(&id, &2);
    assert_eq!(
        obligation.principal_paid + obligation.service_fee_paid,
        UNIT
    );
    assert_eq!(f.client().pay_arrears(&f.id(30), &id, &(34 * UNIT)), value);
    assert_eq!(
        f.client().try_pay_arrears(&f.id(30), &id, &UNIT),
        Err(Ok(Error::PaymentConflict))
    );
    let state = f.client().arrears(&id);
    assert!(arrears::active_episode(&state).unwrap().suspended);
    assert_eq!(arrears::outstanding(&state).unwrap(), 29_700_000);
}

#[test]
fn charge_only_episode_blocks_join_and_completion_until_full_cure() {
    let f = Fixture::new();
    let id = f.viable();
    for period in 2..=6 {
        f.client().contribute(&id, &period);
    }
    let member = f.client().enrollment(&id).request.member;
    f.time(f.dates().join_cutoff);
    f.client().activate_circle(&f.circle);
    let first = f.dates().rounds.get(0).unwrap();
    f.time(first.contribution_deadline + 1);
    f.client().pay_arrears(&f.id(31), &id, &(33 * UNIT));
    assert_eq!(f.client().member_profile(&member).unpaid_deadlines.len(), 0);
    assert_eq!(f.client().member_profile(&member).completed_circles, 0);
    assert_eq!(
        f.client().try_complete_enrollment(&id),
        Err(Ok(Error::InstallmentsOutstanding))
    );
    let other = f.id(90);
    f.client().create_circle(
        &other,
        &CircleRequest {
            duration_months: 6,
            payout_amount: 180 * UNIT,
            cohort: CalendarDate {
                year: 2026,
                month: 12,
                day: 1,
            },
        },
    );
    assert_eq!(
        f.client().try_join(
            &f.id(91),
            &JoinRequest {
                circle_id: other,
                member: member.clone(),
                slot: 2,
                accept_binding: false
            }
        ),
        Err(Ok(Error::MemberInArrears))
    );
    let value = f.client().pay_arrears(&f.id(32), &id, &9_900_000);
    assert_eq!(value.charges, 9_900_000);
    assert_eq!(value.principal, 0);
    assert_eq!(f.client().member_profile(&member).completed_circles, 1);
    assert!(arrears::active_episode(&f.client().arrears(&id)).is_none());
    assert_eq!(f.client().accounting().fees_collected, 18 * UNIT);
    f.client().complete_enrollment(&id);
    assert_eq!(f.client().member_profile(&member).completed_circles, 1);
}

#[test]
fn exact_day_ninety_cash_cure_prevents_conversion() {
    let f = Fixture::new();
    let id = f.viable();
    let first = f.dates().rounds.get(0).unwrap();
    f.time(first.contribution_deadline + arrears::DEFAULT_SECONDS);
    let value = f.client().pay_arrears(&f.id(33), &id, &1_217_700_000);
    assert_eq!(value.principal, 90 * UNIT);
    assert_eq!(value.service_fee, 9 * UNIT);
    assert_eq!(value.charges, 227_700_000);
    assert!(arrears::active_episode(&f.client().arrears(&id)).is_none());
    assert!(!f.client().arrears(&id).default_finalized);
}
