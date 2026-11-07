#![no_std]

//! RoSCA terms, immutable circles, role handover, assessments, stored enrollment,
//! USDC-backed on-time receipts, eligible activation, and enrollment refunds.
//! Payout funding/execution and default/deadline processing remain later work.

pub mod access;
pub mod accounting;
pub mod arrears;
pub mod asset;
pub mod attestation;
pub mod calendar;
pub mod circle;
pub mod enrollment;
pub mod enrollment_refund;
pub mod error;
pub mod formal_default;
pub mod funding;
pub mod groups;
pub mod lifecycle;
pub mod loan;
pub mod obligation;
pub mod payment;
pub mod payout;
pub mod refund;
pub mod refunds;
pub mod reserve;
pub mod rules;
pub mod schedule;

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Vec};

pub use access::{
    AdministratorHandover, HandoverStatus, OperationalRole, PendingHandover, RoleConfig,
};
pub use accounting::AccountingSnapshot;
pub use arrears::{ArrearsCharge, ArrearsEpisode, ArrearsState, ChargeKind, EpisodeStatus};
pub use asset::AssetConfig;
pub use attestation::{
    AssessmentRecord, AssessmentRequest, AssessmentRevocation, EligibilityStatus, EvidenceCategory,
    RevocationStatus,
};
pub use calendar::{CalendarDate, CircleCalendar, RoundDates};
pub use circle::{Circle, CircleRequest};
pub use enrollment::{
    CircleEnrollment, Enrollment, EnrollmentStatus, JoinRequest, MemberProfile, MonthlyReservation,
    SlotEnrollment,
};
pub use enrollment_refund::EnrollmentRefund;
pub use error::Error;
pub use formal_default::DefaultRecord;
pub use funding::{CoverageFunding, FundingQuote, PaymentFunding};
pub use groups::{CircleFunding, DueCircle, FundingGroup, GroupFundingStatus};
pub use lifecycle::{CircleActivation, PoolPosition};
pub use loan::{InterestCharge, Loan, LoanRepayment};
pub use obligation::Obligation;
pub use payment::{ArrearsPayment, InstallmentPayment, PaymentReceipt};
pub use payout::PayoutSettlement;
pub use refund::RefundQuote;
pub use refunds::{
    DefaultRefundReceipt, RefundAssignment, RefundBatch, RefundBatchKey, RefundDiscoveryStage,
};
pub use reserve::{CustodyStatus, ReserveTopUp};
pub use rules::{CircleTemplate, SlotTerms};
pub use schedule::{DatedInstallment, Installment};

#[contract]
pub struct RoscaContract;

#[contractimpl]
impl RoscaContract {
    pub fn extend_group(env: Env, deadline: u64, index: u32) -> Result<(), Error> {
        groups::maintain(&env, deadline, index)
    }
    pub fn extend_circle_index(env: Env, index: u32) -> Result<(), Error> {
        groups::maintain_index(&env, index)
    }
    pub fn extend_payout(env: Env, circle_id: BytesN<32>, period: u32) -> Result<(), Error> {
        payout::maintain(&env, circle_id, period)
    }
    pub fn extend_default(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        formal_default::maintain(&env, enrollment_id)
    }
    pub fn extend_default_index(env: Env, index: u32) -> Result<(), Error> {
        formal_default::maintain_index(&env, index)
    }
    pub fn extend_loan(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        loan::maintain(&env, enrollment_id)
    }
    pub fn extend_interest(env: Env, enrollment_id: BytesN<32>, period: u64) -> Result<(), Error> {
        loan::maintain_interest(&env, enrollment_id, period)
    }
    pub fn extend_loan_repayment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        loan::maintain_receipt(&env, id)
    }

    pub fn funding_status(env: Env, deadline: u64) -> Result<GroupFundingStatus, Error> {
        groups::status(&env, deadline)
    }

    pub fn refund_batch(env: Env, key: RefundBatchKey) -> Result<RefundBatch, Error> {
        refunds::get(&env, key)
    }
    pub fn refund_assignment(
        env: Env,
        enrollment_id: BytesN<32>,
    ) -> Result<RefundAssignment, Error> {
        refunds::assignment(&env, enrollment_id)
    }
    pub fn default_refund_receipt(
        env: Env,
        enrollment_id: BytesN<32>,
    ) -> Result<DefaultRefundReceipt, Error> {
        refunds::receipt(&env, enrollment_id)
    }
    pub fn refund_batch_item(
        env: Env,
        key: RefundBatchKey,
        index: u32,
    ) -> Result<BytesN<32>, Error> {
        refunds::item(&env, key, index)
    }
    pub fn discover_refunds(env: Env, deadline: u64, limit: u32) -> Result<RefundBatch, Error> {
        refunds::discover_normal(&env, deadline, limit)
    }
    pub fn discover_refund_only(
        env: Env,
        id: BytesN<32>,
        limit: u32,
    ) -> Result<RefundBatch, Error> {
        refunds::discover_standalone(&env, id, limit)
    }
    pub fn fund_refunds(env: Env, key: RefundBatchKey) -> Result<RefundBatch, Error> {
        refunds::fund(&env, key)
    }
    pub fn settle_default_refund(
        env: Env,
        key: RefundBatchKey,
        index: u32,
    ) -> Result<DefaultRefundReceipt, Error> {
        refunds::settle(&env, key, index)
    }
    pub fn extend_refund_batch(env: Env, key: RefundBatchKey) -> Result<(), Error> {
        refunds::maintain(&env, key)
    }
    pub fn extend_default_refund(env: Env, key: RefundBatchKey, index: u32) -> Result<(), Error> {
        refunds::maintain_claim(&env, key, index)
    }

    pub fn process_loan(env: Env, enrollment_id: BytesN<32>, limit: u32) -> Result<Loan, Error> {
        loan::process(&env, enrollment_id, limit)
    }
    pub fn loan(env: Env, enrollment_id: BytesN<32>) -> Result<Loan, Error> {
        loan::get(&env, enrollment_id)
    }
    pub fn interest_charge(
        env: Env,
        enrollment_id: BytesN<32>,
        period: u64,
    ) -> Result<InterestCharge, Error> {
        loan::interest(&env, enrollment_id, period)
    }
    pub fn repay_loan(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        amount: i128,
    ) -> Result<LoanRepayment, Error> {
        loan::repay(&env, id, enrollment_id, amount)
    }
    pub fn loan_repayment(env: Env, id: BytesN<32>) -> Result<LoanRepayment, Error> {
        loan::receipt(&env, id)
    }

    pub fn process_default(env: Env, enrollment_id: BytesN<32>) -> Result<DefaultRecord, Error> {
        formal_default::process(&env, enrollment_id)
    }
    pub fn default_record(env: Env, enrollment_id: BytesN<32>) -> Result<DefaultRecord, Error> {
        formal_default::get(&env, enrollment_id)
    }
    pub fn default_count(env: Env) -> u32 {
        formal_default::count(&env)
    }
    pub fn default_at(env: Env, index: u32) -> Result<BytesN<32>, Error> {
        formal_default::at(&env, index)
    }

    pub fn execute_payout(
        env: Env,
        circle_id: BytesN<32>,
        period: u32,
    ) -> Result<PayoutSettlement, Error> {
        payout::execute(&env, circle_id, period)
    }
    pub fn payout(env: Env, circle_id: BytesN<32>, period: u32) -> Result<PayoutSettlement, Error> {
        payout::get(&env, circle_id, period)
    }

    pub fn circle_count(env: Env) -> u32 {
        groups::circle_count(&env)
    }
    pub fn circle_at(env: Env, index: u32) -> Result<BytesN<32>, Error> {
        groups::circle_at(&env, index)
    }
    pub fn due_count(env: Env, deadline: u64) -> u32 {
        groups::count(&env, deadline)
    }
    pub fn due_circle(env: Env, deadline: u64, index: u32) -> Result<DueCircle, Error> {
        groups::due(&env, deadline, index)
    }
    pub fn funding_group(env: Env, deadline: u64) -> Result<FundingGroup, Error> {
        groups::get(&env, deadline)
    }
    pub fn circle_funding(
        env: Env,
        circle_id: BytesN<32>,
        period: u32,
    ) -> Result<CircleFunding, Error> {
        groups::funding(&env, circle_id, period)
    }
    pub fn discover_group(env: Env, deadline: u64, limit: u32) -> Result<FundingGroup, Error> {
        groups::discover(&env, deadline, limit)
    }
    pub fn fund_group_circle(env: Env, deadline: u64, index: u32) -> Result<FundingGroup, Error> {
        groups::fund(&env, deadline, index)
    }

    /// Set initial three role accounts and fix Testnet USDC for a fresh deployment.
    /// The operator also holds administrator authority; assessor/guardian are distinct.
    /// Later administrator handover requires incoming acceptance.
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

    /// Return the current combined administrator/operator.
    pub fn operator(env: Env) -> Result<Address, Error> {
        circle::operator(&env)
    }

    /// Read the current three distinct role accounts.
    pub fn roles(env: Env) -> Result<RoleConfig, Error> {
        access::get(&env)
    }

    pub fn replace_assessor(
        env: Env,
        expected_current: Address,
        replacement: Address,
    ) -> Result<RoleConfig, Error> {
        access::replace_assessor(&env, expected_current, replacement)
    }

    pub fn replace_guardian(
        env: Env,
        expected_current: Address,
        replacement: Address,
    ) -> Result<RoleConfig, Error> {
        access::replace_guardian(&env, expected_current, replacement)
    }

    pub fn propose_handover(
        env: Env,
        id: BytesN<32>,
        incoming: Address,
    ) -> Result<AdministratorHandover, Error> {
        access::propose_handover(&env, id, incoming)
    }

    pub fn cancel_handover(env: Env, id: BytesN<32>) -> Result<AdministratorHandover, Error> {
        access::cancel_handover(&env, id)
    }

    pub fn accept_handover(
        env: Env,
        id: BytesN<32>,
        expected_outgoing: Address,
    ) -> Result<AdministratorHandover, Error> {
        access::accept_handover(&env, id, expected_outgoing)
    }

    pub fn handover(env: Env, id: BytesN<32>) -> Result<AdministratorHandover, Error> {
        access::handover(&env, id)
    }

    pub fn pending_handover(env: Env) -> Result<PendingHandover, Error> {
        access::pending_handover(&env)
    }

    pub fn extend_handover(env: Env, id: BytesN<32>) -> Result<(), Error> {
        access::maintain_handover(&env, id)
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
    /// Stored enrollment separately validates capacity, history, dates, and uniqueness.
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

    /// Member-authorized join with immutable retry identity and binding-join consent.
    pub fn join(env: Env, id: BytesN<32>, request: JoinRequest) -> Result<Enrollment, Error> {
        enrollment::join(&env, id, request)
    }

    pub fn enrollment(env: Env, id: BytesN<32>) -> Result<Enrollment, Error> {
        enrollment::get(&env, id)
    }

    pub fn member_profile(env: Env, member: Address) -> Result<MemberProfile, Error> {
        enrollment::profile(&env, member)
    }

    pub fn circle_enrollment(env: Env, circle_id: BytesN<32>) -> Result<CircleEnrollment, Error> {
        enrollment::state(&env, circle_id)
    }

    /// Inclusive exit deadline; records protected cash for a separate refund claim.
    pub fn exit_enrollment(env: Env, id: BytesN<32>) -> Result<Enrollment, Error> {
        enrollment::exit(&env, id)
    }

    /// An enrolled member or current operator finalizes mandatory cancellation.
    pub fn cancel_underfilled(
        env: Env,
        circle_id: BytesN<32>,
        by: Address,
    ) -> Result<CircleEnrollment, Error> {
        enrollment::cancel_underfilled(&env, circle_id, by)
    }

    /// Finalize eligible enrollment and release its member-paid escrow once.
    /// Pool-owned vacancies and unfunded discounts do not require a buffer.
    pub fn activate_circle(env: Env, circle_id: BytesN<32>) -> Result<CircleActivation, Error> {
        lifecycle::activate(&env, circle_id)
    }

    /// Historical cutoff snapshot; current cash remains in circle_enrollment.
    pub fn circle_activation(env: Env, circle_id: BytesN<32>) -> Result<CircleActivation, Error> {
        lifecycle::get(&env, circle_id)
    }

    pub fn extend_activation(env: Env, circle_id: BytesN<32>) -> Result<(), Error> {
        lifecycle::maintain(&env, circle_id)
    }

    /// Member claims their whole protected enrollment exit/cancellation refund.
    /// The recipient and amount are derived solely from the ended enrollment.
    pub fn claim_enrollment_refund(env: Env, id: BytesN<32>) -> Result<EnrollmentRefund, Error> {
        enrollment_refund::claim(&env, id)
    }

    pub fn enrollment_refund(env: Env, id: BytesN<32>) -> Result<EnrollmentRefund, Error> {
        enrollment_refund::get(&env, id)
    }

    pub fn extend_enrollment_refund(env: Env, id: BytesN<32>) -> Result<(), Error> {
        enrollment_refund::maintain(&env, id)
    }

    /// Pay the whole remaining installment through its inclusive deadline.
    /// Late payments require ordered lifecycle catch-up.
    pub fn contribute(
        env: Env,
        enrollment_id: BytesN<32>,
        period: u32,
    ) -> Result<InstallmentPayment, Error> {
        payment::contribute(&env, enrollment_id, period)
    }

    /// Partial/full on-time payment with an independent durable retry identity.
    pub fn pay_installment(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        period: u32,
        amount: i128,
    ) -> Result<PaymentReceipt, Error> {
        payment::pay(&env, id, enrollment_id, period, amount)
    }

    pub fn payment_receipt(env: Env, id: BytesN<32>) -> Result<PaymentReceipt, Error> {
        payment::receipt(&env, id)
    }

    pub fn obligation(
        env: Env,
        enrollment_id: BytesN<32>,
        period: u32,
    ) -> Result<Obligation, Error> {
        obligation::get(&env, enrollment_id, period)
    }

    pub fn extend_payment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        payment::maintain_receipt(&env, id)
    }

    pub fn extend_obligation(
        env: Env,
        enrollment_id: BytesN<32>,
        period: u32,
    ) -> Result<(), Error> {
        obligation::maintain(&env, enrollment_id, period)
    }

    /// Settle oldest overdue installments, then assessed penalties/daily fees.
    pub fn pay_arrears(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        amount: i128,
    ) -> Result<ArrearsPayment, Error> {
        payment::pay_arrears(&env, id, enrollment_id, amount)
    }

    pub fn arrears_payment(env: Env, id: BytesN<32>) -> Result<ArrearsPayment, Error> {
        payment::arrears_receipt(&env, id)
    }

    pub fn process_arrears(env: Env, enrollment_id: BytesN<32>) -> Result<ArrearsState, Error> {
        arrears::process(&env, enrollment_id)
    }

    pub fn arrears(env: Env, enrollment_id: BytesN<32>) -> Result<ArrearsState, Error> {
        arrears::get(&env, enrollment_id)
    }

    pub fn extend_arrears(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        arrears::maintain(&env, enrollment_id)
    }

    /// Count objectively fully paid participation once, retaining scheduled capacity.
    pub fn complete_enrollment(env: Env, id: BytesN<32>) -> Result<Enrollment, Error> {
        payment::complete(&env, id)
    }

    pub fn extend_enrollment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        enrollment::maintain(&env, id)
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

#[cfg(test)]
mod test;

#[cfg(test)]
mod group_test;

#[cfg(test)]
mod payout_test;

#[cfg(test)]
mod loan_test;

#[cfg(test)]
mod refund_test;
