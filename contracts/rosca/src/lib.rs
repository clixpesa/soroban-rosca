#![no_std]

//! RoSCA terms, explicit calendars, immutable stored circles, funding/refund
//! quotes, and a pure accounting core. Enrollment and transfers remain pending.

pub mod accounting;
pub mod calendar;
pub mod circle;
pub mod error;
pub mod funding;
pub mod refund;
pub mod rules;
pub mod schedule;

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Vec};

pub use calendar::{CalendarDate, CircleCalendar, RoundDates};
pub use circle::{Circle, CircleRequest};
pub use error::Error;
pub use funding::{CoverageFunding, FundingQuote, PaymentFunding};
pub use refund::RefundQuote;
pub use rules::{CircleTemplate, SlotTerms};
pub use schedule::{DatedInstallment, Installment};

#[contract]
pub struct RoscaContract;

#[contractimpl]
impl RoscaContract {
    /// Set the fixed circle-creation operator at deployment.
    /// This confers no token-transfer, treasury, assessor, or upgrade authority.
    pub fn __constructor(env: Env, operator: Address) -> Result<(), Error> {
        circle::initialize(&env, operator)
    }

    /// Return the fixed operator authorized to create circle records.
    pub fn operator(env: Env) -> Result<Address, Error> {
        circle::operator(&env)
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
