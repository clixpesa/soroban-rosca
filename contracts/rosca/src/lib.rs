#![no_std]

//! Read-only RoSCA terms, schedules, funding/refund quotes, and a pure accounting
//! core for later lifecycle integration. Enrollment and transfers remain pending.

pub mod accounting;
pub mod error;
pub mod funding;
pub mod refund;
pub mod rules;
pub mod schedule;

use soroban_sdk::{contract, contractimpl, Env, Vec};

pub use error::Error;
pub use funding::{CoverageFunding, FundingQuote, PaymentFunding};
pub use refund::RefundQuote;
pub use rules::{CircleTemplate, SlotTerms};
pub use schedule::Installment;

#[contract]
pub struct RoscaContract;

#[contractimpl]
impl RoscaContract {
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
