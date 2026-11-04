#![no_std]

//! RoSCA terms, immutable circles, USDC-backed reserves, initial role controls,
//! and versioned assessments. Member enrollment and financial settlement remain
//! pending; assessment validity alone does not establish circle affordability.

pub mod access;
pub mod accounting;
pub mod asset;
pub mod attestation;
pub mod calendar;
pub mod circle;
pub mod error;
pub mod funding;
pub mod refund;
pub mod reserve;
pub mod rules;
pub mod schedule;

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Vec};

pub use access::RoleConfig;
pub use accounting::AccountingSnapshot;
pub use asset::AssetConfig;
pub use attestation::{
    AssessmentRecord, AssessmentRequest, AssessmentRevocation, EligibilityStatus, EvidenceCategory,
};
pub use calendar::{CalendarDate, CircleCalendar, RoundDates};
pub use circle::{Circle, CircleRequest};
pub use error::Error;
pub use funding::{CoverageFunding, FundingQuote, PaymentFunding};
pub use refund::RefundQuote;
pub use reserve::{CustodyStatus, ReserveTopUp};
pub use rules::{CircleTemplate, SlotTerms};
pub use schedule::{DatedInstallment, Installment};

#[contract]
pub struct RoscaContract;

#[contractimpl]
impl RoscaContract {
    /// Fix the three role accounts and Testnet USDC SAC for a fresh deployment.
    /// The operator also holds administrator authority; assessor/guardian are distinct.
    /// Role rotation and administrator handover are not exposed in this initial layer.
    pub fn __constructor(
        env: Env,
        operator: Address,
        assessor: Address,
        guardian: Address,
        usdc: Address,
    ) -> Result<(), Error> {
        circle::initialize(&env, operator)?;
        access::initialize(&env, assessor, guardian)?;
        asset::initialize(&env, usdc)?;
        reserve::initialize(&env)
    }

    /// Return the fixed circle-creation and reserve-funding operator.
    pub fn operator(env: Env) -> Result<Address, Error> {
        circle::operator(&env)
    }

    /// Read the fixed initial administrator/operator, assessor, and guardian accounts.
    pub fn roles(env: Env) -> Result<RoleConfig, Error> {
        access::get(&env)
    }

    /// Read the guardian's new-enrollment pause flag.
    /// Existing circle creation, reserve deposits, and assessment updates stay available.
    pub fn enrollment_paused(env: Env) -> Result<bool, Error> {
        access::paused(&env)
    }

    pub fn pause_enrollment(env: Env) -> Result<(), Error> {
        access::set_paused(&env, true)
    }

    pub fn resume_enrollment(env: Env) -> Result<(), Error> {
        access::set_paused(&env, false)
    }

    /// Record the authorized assessor's next member version, or return an exact retry.
    pub fn submit_assessment(
        env: Env,
        request: AssessmentRequest,
    ) -> Result<AssessmentRecord, Error> {
        attestation::submit(&env, request)
    }

    /// Read the current record even when expired, revoked, or ineligible.
    pub fn assessment(env: Env, member: Address) -> Result<AssessmentRecord, Error> {
        attestation::get(&env, member)
    }

    /// Validate current claim status and time, without checking any proposed circle.
    /// Future enrollment must separately validate capacity, history, dates, and uniqueness.
    pub fn eligible_assessment(env: Env, member: Address) -> Result<AssessmentRecord, Error> {
        attestation::eligible(&env, member)
    }

    /// Revoke the current member version as administrator or still-authorized issuer.
    pub fn revoke_assessment(
        env: Env,
        member: Address,
        version: u64,
        by: Address,
    ) -> Result<AssessmentRecord, Error> {
        attestation::revoke(&env, member, version, by)
    }

    /// Anyone may maintain one current assessment/version identity and instance/code TTL.
    pub fn extend_assessment(env: Env, member: Address) -> Result<(), Error> {
        attestation::maintain(&env, member)
    }

    /// Read the immutable network-specific asset binding.
    pub fn asset(env: Env) -> Result<AssetConfig, Error> {
        asset::get(&env)
    }

    /// Read the stored ledger, without assuming that token backing is intact.
    pub fn accounting(env: Env) -> Result<AccountingSnapshot, Error> {
        reserve::accounting(&env)
    }

    /// Compare actual USDC with recorded cash, including excess or shortfall.
    pub fn custody(env: Env) -> Result<CustodyStatus, Error> {
        reserve::custody(&env)
    }

    /// Deposit the operator's USDC once per ID; an exact retry returns its receipt.
    pub fn top_up(env: Env, id: BytesN<32>, amount: i128) -> Result<ReserveTopUp, Error> {
        reserve::top_up(&env, id, amount)
    }

    pub fn top_up_receipt(env: Env, id: BytesN<32>) -> Result<ReserveTopUp, Error> {
        reserve::get_top_up(&env, id)
    }

    /// Anyone may maintain one existing receipt and the instance/code TTL.
    pub fn extend_top_up(env: Env, id: BytesN<32>) -> Result<(), Error> {
        reserve::maintain_top_up(&env, id)
    }

    /// Preview explicit dates without creating or enrolling a circle.
    pub fn calendar(
        env: Env,
        duration_months: u32,
        cohort: CalendarDate,
    ) -> Result<CircleCalendar, Error> {
        calendar::build(&env, duration_months, cohort)
    }

    /// Create an immutable circle record with operator authorization.
    /// A retry with the same ID and parameters returns the original record.
    pub fn create_circle(
        env: Env,
        id: BytesN<32>,
        request: CircleRequest,
    ) -> Result<Circle, Error> {
        circle::create(&env, id, request)
    }

    /// Read a circle's original calendar and slot terms.
    pub fn circle(env: Env, id: BytesN<32>) -> Result<Circle, Error> {
        circle::get(&env, id)
    }

    /// Read a slot's snapshotted terms rather than the current generic rules.
    pub fn circle_terms(env: Env, id: BytesN<32>, slot: u32) -> Result<SlotTerms, Error> {
        let circle = circle::get(&env, id)?;
        if slot == 0 {
            return Err(Error::InvalidSlot);
        }
        circle.slots.get(slot - 1).ok_or(Error::InvalidSlot)
    }

    /// Read an installment from the stored circle's terms and round dates.
    /// This view does not establish whether the installment has been paid.
    pub fn circle_installment(
        env: Env,
        id: BytesN<32>,
        slot: u32,
        period: u32,
    ) -> Result<DatedInstallment, Error> {
        let circle = circle::get(&env, id)?;
        if slot == 0 {
            return Err(Error::InvalidSlot);
        }
        let terms = circle.slots.get(slot - 1).ok_or(Error::InvalidSlot)?;
        let installment = schedule::installment_from_terms(&terms, period)?;
        let dates = circle
            .calendar
            .rounds
            .get(period - 1)
            .ok_or(Error::InvalidPeriod)?;
        Ok(DatedInstallment { installment, dates })
    }

    /// Extend one circle record and its contract instance TTL.
    /// Anyone may pay for maintenance; the financial terms remain immutable.
    pub fn extend_circle(env: Env, id: BytesN<32>) -> Result<(), Error> {
        circle::maintain(&env, id)
    }

    /// Return the fixed full-circle totals for a valid duration, payout, and slot.
    /// All amounts use seven-decimal USDC atomic units.
    pub fn terms(duration_months: u32, payout_amount: i128, slot: u32) -> Result<SlotTerms, Error> {
        rules::terms(duration_months, payout_amount, slot)
    }

    /// Return the nine launch amount/duration templates without creating circles.
    pub fn launch_templates(env: Env) -> Vec<CircleTemplate> {
        rules::launch_templates(&env)
    }

    /// Return one period's base, fee, pool-funded reward, and member payment.
    pub fn installment(
        duration_months: u32,
        payout_amount: i128,
        slot: u32,
        period: u32,
    ) -> Result<Installment, Error> {
        schedule::installment(duration_months, payout_amount, slot, period)
    }

    /// Return the complete slot schedule in contribution-period order.
    pub fn schedule(
        env: Env,
        duration_months: u32,
        payout_amount: i128,
        slot: u32,
    ) -> Result<Vec<Installment>, Error> {
        schedule::schedule(&env, duration_months, payout_amount, slot)
    }

    /// Quote alternative full-payment and pool-coverage accounting paths.
    /// Does not receive funds, cover an installment, or create a receivable.
    pub fn funding(
        duration_months: u32,
        payout_amount: i128,
        slot: u32,
        period: u32,
    ) -> Result<FundingQuote, Error> {
        funding::quote(duration_months, payout_amount, slot, period)
    }

    /// Quote pre-payout default credit using actual member payments only.
    /// Does not establish refund eligibility, settle a refund, or create debt.
    pub fn refund_quote(
        paid_contributions: i128,
        service_fees: i128,
        penalties: i128,
        daily_fees: i128,
    ) -> Result<RefundQuote, Error> {
        refund::quote(paid_contributions, service_fees, penalties, daily_fees)
    }
}
