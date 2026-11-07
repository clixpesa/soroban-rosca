#![no_std]

//! RoSCA lifecycle policy, immutable schedules, roles, assessments, payments,
//! funding groups, payouts, defaults, loans and refunds. Custody is bound to a
//! separate immutable core-authorized reserve contract.

pub mod access;
pub mod accounting;
pub mod arrears;
pub mod asset;
pub mod attestation;
pub mod calendar;
pub mod circle;
mod compact;
pub mod enrollment;
pub mod enrollment_refund;
pub mod error;
pub mod events;
pub mod formal_default;
pub mod funding;
pub mod groups;
pub mod lifecycle;
pub mod loan;
mod loan_types;
pub mod obligation;
pub mod payment;
pub mod payout;
pub mod refund;
pub mod refunds;
pub mod reserve;
pub mod rules;
pub mod schedule;

use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, IntoVal, Val};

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
pub use payment::{ArrearsPayment, PaymentReceipt};
pub use payout::PayoutSettlement;
pub use refund::RefundQuote;
pub use refunds::{
    DefaultRefundReceipt, RefundAssignment, RefundBatch, RefundBatchKey, RefundDiscoveryStage,
};
pub use reserve::{CustodyStatus, ReserveTopUp};
pub use rules::{CircleTemplate, SlotTerms};
pub use schedule::{DatedInstallment, Installment};

#[contract]
pub struct Rosca;
pub use Rosca as RoscaContract;
mod client;
pub use client::Client as RoscaContractClient;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReadRequest {
    FundingStatus(u64),
    RefundBatch(RefundBatchKey),
    RefundAssignment(BytesN<32>),
    DefaultRefundReceipt(BytesN<32>),
    RefundBatchItem(RefundBatchKey, u32),
    Loan(BytesN<32>),
    InterestCharge(BytesN<32>, u64),
    LoanRepayment(BytesN<32>),
    DefaultRecord(BytesN<32>),
    DefaultCount,
    DefaultAt(u32),
    Payout(BytesN<32>, u32),
    CircleCount,
    CircleAt(u32),
    DueCount(u64),
    DueCircle(u64, u32),
    FundingGroup(u64),
    CircleFunding(BytesN<32>, u32),
    Operator,
    Roles,
    Handover(BytesN<32>),
    PendingHandover,
    EnrollmentPaused,
    Assessment(Address),
    EligibleAssessment(Address),
    Enrollment(BytesN<32>),
    MemberProfile(Address),
    CircleEnrollment(BytesN<32>),
    CircleActivation(BytesN<32>),
    EnrollmentRefund(BytesN<32>),
    PaymentReceipt(BytesN<32>),
    Obligation(BytesN<32>, u32),
    ArrearsPayment(BytesN<32>),
    Arrears(BytesN<32>),
    Asset,
    ReserveAddress,
    Accounting,
    Custody,
    TopUpReceipt(BytesN<32>),
    Circle(BytesN<32>),
    LoanManagerAddress,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MaintenanceRequest {
    ExtendGroup(u64, u32),
    ExtendCircleIndex(u32),
    ExtendPayout(BytesN<32>, u32),
    ExtendDefault(BytesN<32>),
    ExtendDefaultIndex(u32),
    ExtendLoan(BytesN<32>),
    ExtendInterest(BytesN<32>, u64),
    ExtendLoanRepayment(BytesN<32>),
    ExtendRefundBatch(RefundBatchKey),
    ExtendDefaultRefund(RefundBatchKey, u32),
    ExtendHandover(BytesN<32>),
    ExtendAssessment(Address),
    ExtendActivation(BytesN<32>),
    ExtendEnrollmentRefund(BytesN<32>),
    ExtendPayment(BytesN<32>),
    ExtendObligation(BytesN<32>, u32),
    ExtendArrears(BytesN<32>),
    ExtendEnrollment(BytesN<32>),
    ExtendTopUp(BytesN<32>),
    ExtendCircle(BytesN<32>),
}
impl Rosca {
    fn extend_group(env: Env, deadline: u64, index: u32) -> Result<(), Error> {
        groups::maintain(&env, deadline, index)
    }
    fn extend_circle_index(env: Env, index: u32) -> Result<(), Error> {
        groups::maintain_index(&env, index)
    }
    fn extend_payout(env: Env, circle_id: BytesN<32>, period: u32) -> Result<(), Error> {
        payout::maintain(&env, circle_id, period)
    }
    fn extend_default(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        formal_default::maintain(&env, enrollment_id)
    }
    fn extend_default_index(env: Env, index: u32) -> Result<(), Error> {
        formal_default::maintain_index(&env, index)
    }
    fn extend_loan(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        loan::maintain(&env, enrollment_id)
    }
    fn extend_interest(env: Env, enrollment_id: BytesN<32>, period: u64) -> Result<(), Error> {
        loan::maintain_interest(&env, enrollment_id, period)
    }
    fn extend_loan_repayment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        loan::maintain_receipt(&env, id)
    }
    fn funding_status(env: Env, deadline: u64) -> Result<GroupFundingStatus, Error> {
        groups::status(&env, deadline)
    }
    fn refund_batch(env: Env, key: RefundBatchKey) -> Result<RefundBatch, Error> {
        refunds::get(&env, key)
    }
    fn refund_assignment(env: Env, enrollment_id: BytesN<32>) -> Result<RefundAssignment, Error> {
        refunds::assignment(&env, enrollment_id)
    }
    fn default_refund_receipt(
        env: Env,
        enrollment_id: BytesN<32>,
    ) -> Result<DefaultRefundReceipt, Error> {
        refunds::receipt(&env, enrollment_id)
    }
    fn refund_batch_item(env: Env, key: RefundBatchKey, index: u32) -> Result<BytesN<32>, Error> {
        refunds::item(&env, key, index)
    }
    fn extend_refund_batch(env: Env, key: RefundBatchKey) -> Result<(), Error> {
        refunds::maintain(&env, key)
    }
    fn extend_default_refund(env: Env, key: RefundBatchKey, index: u32) -> Result<(), Error> {
        refunds::maintain_claim(&env, key, index)
    }
    fn loan(env: Env, enrollment_id: BytesN<32>) -> Result<Val, Error> {
        loan::record_value(&env, 0, enrollment_id, 0)
    }
    fn interest_charge(env: Env, enrollment_id: BytesN<32>, period: u64) -> Result<Val, Error> {
        loan::record_value(&env, 1, enrollment_id, period)
    }
    fn loan_repayment(env: Env, id: BytesN<32>) -> Result<Val, Error> {
        loan::record_value(&env, 2, id, 0)
    }
    fn default_record(env: Env, enrollment_id: BytesN<32>) -> Result<DefaultRecord, Error> {
        formal_default::get(&env, enrollment_id)
    }
    fn default_count(env: Env) -> u32 {
        formal_default::count(&env)
    }
    fn default_at(env: Env, index: u32) -> Result<BytesN<32>, Error> {
        formal_default::at(&env, index)
    }
    fn payout(env: Env, circle_id: BytesN<32>, period: u32) -> Result<PayoutSettlement, Error> {
        payout::get(&env, circle_id, period)
    }
    fn circle_count(env: Env) -> u32 {
        groups::circle_count(&env)
    }
    fn circle_at(env: Env, index: u32) -> Result<BytesN<32>, Error> {
        groups::circle_at(&env, index)
    }
    fn due_count(env: Env, deadline: u64) -> u32 {
        groups::count(&env, deadline)
    }
    fn due_circle(env: Env, deadline: u64, index: u32) -> Result<DueCircle, Error> {
        groups::due(&env, deadline, index)
    }
    fn funding_group(env: Env, deadline: u64) -> Result<FundingGroup, Error> {
        groups::get(&env, deadline)
    }
    fn circle_funding(
        env: Env,
        circle_id: BytesN<32>,
        period: u32,
    ) -> Result<CircleFunding, Error> {
        groups::funding(&env, circle_id, period)
    }
    fn operator(env: Env) -> Result<Address, Error> {
        circle::operator(&env)
    }
    fn roles(env: Env) -> Result<RoleConfig, Error> {
        access::get(&env)
    }
    fn handover(env: Env, id: BytesN<32>) -> Result<AdministratorHandover, Error> {
        access::handover(&env, id)
    }
    fn pending_handover(env: Env) -> Result<PendingHandover, Error> {
        access::pending_handover(&env)
    }
    fn extend_handover(env: Env, id: BytesN<32>) -> Result<(), Error> {
        access::maintain_handover(&env, id)
    }
    fn enrollment_paused(env: Env) -> Result<bool, Error> {
        access::paused(&env)
    }
    fn assessment(env: Env, member: Address) -> Result<AssessmentRecord, Error> {
        attestation::get(&env, member)
    }
    fn eligible_assessment(env: Env, member: Address) -> Result<AssessmentRecord, Error> {
        attestation::eligible(&env, member)
    }
    fn extend_assessment(env: Env, member: Address) -> Result<(), Error> {
        attestation::maintain(&env, member)
    }
    fn enrollment(env: Env, id: BytesN<32>) -> Result<Enrollment, Error> {
        enrollment::get(&env, id)
    }
    fn member_profile(env: Env, member: Address) -> Result<MemberProfile, Error> {
        enrollment::profile(&env, member)
    }
    fn circle_enrollment(env: Env, circle_id: BytesN<32>) -> Result<CircleEnrollment, Error> {
        enrollment::state(&env, circle_id)
    }
    fn circle_activation(env: Env, circle_id: BytesN<32>) -> Result<CircleActivation, Error> {
        lifecycle::get(&env, circle_id)
    }
    fn extend_activation(env: Env, circle_id: BytesN<32>) -> Result<(), Error> {
        lifecycle::maintain(&env, circle_id)
    }
    fn enrollment_refund(env: Env, id: BytesN<32>) -> Result<EnrollmentRefund, Error> {
        enrollment_refund::get(&env, id)
    }
    fn extend_enrollment_refund(env: Env, id: BytesN<32>) -> Result<(), Error> {
        enrollment_refund::maintain(&env, id)
    }
    fn payment_receipt(env: Env, id: BytesN<32>) -> Result<PaymentReceipt, Error> {
        payment::receipt(&env, id)
    }
    fn obligation(env: Env, enrollment_id: BytesN<32>, period: u32) -> Result<Obligation, Error> {
        obligation::get(&env, enrollment_id, period)
    }
    fn extend_payment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        payment::maintain_receipt(&env, id)
    }
    fn extend_obligation(env: Env, enrollment_id: BytesN<32>, period: u32) -> Result<(), Error> {
        obligation::maintain(&env, enrollment_id, period)
    }
    fn arrears_payment(env: Env, id: BytesN<32>) -> Result<ArrearsPayment, Error> {
        payment::arrears_receipt(&env, id)
    }
    fn arrears(env: Env, enrollment_id: BytesN<32>) -> Result<ArrearsState, Error> {
        arrears::get(&env, enrollment_id)
    }
    fn extend_arrears(env: Env, enrollment_id: BytesN<32>) -> Result<(), Error> {
        arrears::maintain(&env, enrollment_id)
    }
    fn extend_enrollment(env: Env, id: BytesN<32>) -> Result<(), Error> {
        enrollment::maintain(&env, id)
    }
    fn asset(env: Env) -> Result<AssetConfig, Error> {
        asset::get(&env)
    }
    fn accounting(env: Env) -> Result<AccountingSnapshot, Error> {
        reserve::accounting(&env)
    }
    fn custody(env: Env) -> Result<CustodyStatus, Error> {
        reserve::custody(&env)
    }
    fn top_up_receipt(env: Env, id: BytesN<32>) -> Result<ReserveTopUp, Error> {
        reserve::get_top_up(&env, id)
    }
    fn extend_top_up(env: Env, id: BytesN<32>) -> Result<(), Error> {
        reserve::maintain_top_up(&env, id)
    }
    fn circle(env: Env, id: BytesN<32>) -> Result<Circle, Error> {
        circle::get(&env, id)
    }
    fn extend_circle(env: Env, id: BytesN<32>) -> Result<(), Error> {
        circle::maintain(&env, id)
    }
}
#[contractimpl]
impl Rosca {
    pub fn read(env: Env, request: soroban_sdk::Vec<Val>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            use soroban_sdk::EnvBase;
            let mut values = [Val::VOID.to_val(); 3];
            env.vec_unpack_to_slice(request.to_object(), &mut values)
                .map_err(|_| Error::InvalidRequest)?;
            let selector: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[0])
                .map_err(|_| Error::InvalidRequest)?;
            match selector {
                0 => {
                    let deadline: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::funding_status(env.clone(), deadline).map(|value| value.into_val(&env))
                }
                1 => {
                    let key: RefundBatchKey =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::refund_batch(env.clone(), key).map(|value| value.into_val(&env))
                }
                2 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::refund_assignment(env.clone(), enrollment_id)
                        .map(|value| value.into_val(&env))
                }
                3 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::default_refund_receipt(env.clone(), enrollment_id)
                        .map(|value| value.into_val(&env))
                }
                4 => {
                    let key: RefundBatchKey =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::refund_batch_item(env.clone(), key, index)
                        .map(|value| value.into_val(&env))
                }
                5 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::loan(env.clone(), enrollment_id).map(|value| value.into_val(&env))
                }
                6 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::interest_charge(env.clone(), enrollment_id, period)
                        .map(|value| value.into_val(&env))
                }
                7 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::loan_repayment(env.clone(), id).map(|value| value.into_val(&env))
                }
                8 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::default_record(env.clone(), enrollment_id)
                        .map(|value| value.into_val(&env))
                }
                9 => Ok(Self::default_count(env.clone()).into_val(&env)),
                10 => {
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::default_at(env.clone(), index).map(|value| value.into_val(&env))
                }
                11 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::payout(env.clone(), circle_id, period).map(|value| value.into_val(&env))
                }
                12 => Ok(Self::circle_count(env.clone()).into_val(&env)),
                13 => {
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::circle_at(env.clone(), index).map(|value| value.into_val(&env))
                }
                14 => {
                    let deadline: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Ok(Self::due_count(env.clone(), deadline).into_val(&env))
                }
                15 => {
                    let deadline: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::due_circle(env.clone(), deadline, index).map(|value| value.into_val(&env))
                }
                16 => {
                    let deadline: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::funding_group(env.clone(), deadline).map(|value| value.into_val(&env))
                }
                17 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::circle_funding(env.clone(), circle_id, period)
                        .map(|value| value.into_val(&env))
                }
                18 => Self::operator(env.clone()).map(|value| value.into_val(&env)),
                19 => Self::roles(env.clone()).map(|value| value.into_val(&env)),
                20 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::handover(env.clone(), id).map(|value| value.into_val(&env))
                }
                21 => Self::pending_handover(env.clone()).map(|value| value.into_val(&env)),
                22 => Self::enrollment_paused(env.clone()).map(|value| value.into_val(&env)),
                23 => {
                    let member: Address = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::assessment(env.clone(), member).map(|value| value.into_val(&env))
                }
                24 => {
                    let member: Address = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::eligible_assessment(env.clone(), member).map(|value| value.into_val(&env))
                }
                25 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::enrollment(env.clone(), id).map(|value| value.into_val(&env))
                }
                26 => {
                    let member: Address = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::member_profile(env.clone(), member).map(|value| value.into_val(&env))
                }
                27 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::circle_enrollment(env.clone(), circle_id)
                        .map(|value| value.into_val(&env))
                }
                28 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::circle_activation(env.clone(), circle_id)
                        .map(|value| value.into_val(&env))
                }
                29 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::enrollment_refund(env.clone(), id).map(|value| value.into_val(&env))
                }
                30 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::payment_receipt(env.clone(), id).map(|value| value.into_val(&env))
                }
                31 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::obligation(env.clone(), enrollment_id, period)
                        .map(|value| value.into_val(&env))
                }
                32 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::arrears_payment(env.clone(), id).map(|value| value.into_val(&env))
                }
                33 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::arrears(env.clone(), enrollment_id).map(|value| value.into_val(&env))
                }
                34 => Self::asset(env.clone()).map(|value| value.into_val(&env)),
                35 => Ok(reserve::address(&env)?.into_val(&env)),
                36 => Self::accounting(env.clone()).map(|value| value.into_val(&env)),
                37 => Self::custody(env.clone()).map(|value| value.into_val(&env)),
                38 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::top_up_receipt(env.clone(), id).map(|value| value.into_val(&env))
                }
                39 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::circle(env.clone(), id).map(|value| value.into_val(&env))
                }
                40 => loan::address(&env).map(|value| value.into_val(&env)),
                _ => Err(Error::InvalidRequest),
            }
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn maintain(env: Env, request: soroban_sdk::Vec<Val>) -> Result<(), soroban_sdk::Error> {
        let boundary_result: Result<(), Error> = (|| {
            use soroban_sdk::EnvBase;
            let mut values = [Val::VOID.to_val(); 3];
            env.vec_unpack_to_slice(request.to_object(), &mut values)
                .map_err(|_| Error::InvalidRequest)?;
            let selector: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[0])
                .map_err(|_| Error::InvalidRequest)?;
            match selector {
                0 => {
                    let deadline: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_group(env.clone(), deadline, index)
                }
                1 => {
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_circle_index(env.clone(), index)
                }
                2 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_payout(env.clone(), circle_id, period)
                }
                3 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_default(env.clone(), enrollment_id)
                }
                4 => {
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_default_index(env.clone(), index)
                }
                5 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_loan(env.clone(), enrollment_id)
                }
                6 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u64 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_interest(env.clone(), enrollment_id, period)
                }
                7 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_loan_repayment(env.clone(), id)
                }
                8 => {
                    let key: RefundBatchKey =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_refund_batch(env.clone(), key)
                }
                9 => {
                    let key: RefundBatchKey =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let index: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_default_refund(env.clone(), key, index)
                }
                10 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_handover(env.clone(), id)
                }
                11 => {
                    let member: Address = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_assessment(env.clone(), member)
                }
                12 => {
                    let circle_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_activation(env.clone(), circle_id)
                }
                13 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_enrollment_refund(env.clone(), id)
                }
                14 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_payment(env.clone(), id)
                }
                15 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    let period: u32 = soroban_sdk::TryFromVal::try_from_val(&env, &values[2])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_obligation(env.clone(), enrollment_id, period)
                }
                16 => {
                    let enrollment_id: BytesN<32> =
                        soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                            .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_arrears(env.clone(), enrollment_id)
                }
                17 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_enrollment(env.clone(), id)
                }
                18 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_top_up(env.clone(), id)
                }
                19 => {
                    let id: BytesN<32> = soroban_sdk::TryFromVal::try_from_val(&env, &values[1])
                        .map_err(|_| Error::InvalidRequest)?;
                    Self::extend_circle(env.clone(), id)
                }
                _ => Err(Error::InvalidRequest),
            }
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn discover_refunds(
        env: Env,
        deadline: u64,
        limit: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<RefundBatch, Error> =
                (|| refunds::discover_normal(&env, deadline, limit))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn discover_refund_only(
        env: Env,
        id: BytesN<32>,
        limit: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<RefundBatch, Error> =
                (|| refunds::discover_standalone(&env, id, limit))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn fund_refunds(env: Env, key: RefundBatchKey) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<RefundBatch, Error> = (|| refunds::fund(&env, key))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn settle_default_refund(
        env: Env,
        key: RefundBatchKey,
        index: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<DefaultRefundReceipt, Error> =
                (|| refunds::settle(&env, key, index))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn process_loan(
        env: Env,
        enrollment_id: BytesN<32>,
        limit: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<Val, Error> = (|| loan::process(&env, enrollment_id, limit))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn repay_loan(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        amount: i128,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<LoanRepayment, Error> =
                (|| loan::repay(&env, id, enrollment_id, amount))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn process_default(env: Env, enrollment_id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<DefaultRecord, Error> =
                (|| formal_default::process(&env, enrollment_id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn execute_payout(
        env: Env,
        circle_id: BytesN<32>,
        period: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<PayoutSettlement, Error> =
                (|| payout::execute(&env, circle_id, period))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn discover_group(env: Env, deadline: u64, limit: u32) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<FundingGroup, Error> =
                (|| groups::discover(&env, deadline, limit))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn fund_group_circle(
        env: Env,
        deadline: u64,
        index: u32,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<FundingGroup, Error> = (|| groups::fund(&env, deadline, index))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn __constructor(
        env: Env,
        operator: Address,
        assessor: Address,
        guardian: Address,
        usdc: Address,
        reserve: Address,
        loans: Address,
    ) -> Result<(), soroban_sdk::Error> {
        let boundary_result: Result<(), Error> = (|| {
            circle::initialize(&env, operator)?;
            access::initialize(&env, assessor, guardian)?;
            asset::initialize(&env, usdc)?;
            reserve::initialize(&env, reserve)?;
            loan::initialize(&env, loans)
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn replace_assessor(
        env: Env,
        expected_current: Address,
        replacement: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<RoleConfig, Error> =
                (|| access::replace_assessor(&env, expected_current, replacement))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn replace_guardian(
        env: Env,
        expected_current: Address,
        replacement: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<RoleConfig, Error> =
                (|| access::replace_guardian(&env, expected_current, replacement))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn propose_handover(
        env: Env,
        id: BytesN<32>,
        incoming: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<AdministratorHandover, Error> =
                (|| access::propose_handover(&env, id, incoming))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn cancel_handover(env: Env, id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<AdministratorHandover, Error> =
                (|| access::cancel_handover(&env, id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn accept_handover(
        env: Env,
        id: BytesN<32>,
        expected_outgoing: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<AdministratorHandover, Error> =
                (|| access::accept_handover(&env, id, expected_outgoing))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn pause_enrollment(env: Env) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<(), Error> = (|| access::set_paused(&env, true))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn resume_enrollment(env: Env) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<(), Error> = (|| access::set_paused(&env, false))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn submit_assessment(
        env: Env,
        request: AssessmentRequest,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<AssessmentRecord, Error> = (|| attestation::submit(&env, request))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn revoke_assessment(
        env: Env,
        member: Address,
        version: u64,
        by: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<AssessmentRecord, Error> =
                (|| attestation::revoke(&env, member, version, by))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn join(env: Env, id: BytesN<32>, request: JoinRequest) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<Enrollment, Error> = (|| enrollment::join(&env, id, request))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn exit_enrollment(env: Env, id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<Enrollment, Error> = (|| enrollment::exit(&env, id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn cancel_underfilled(
        env: Env,
        circle_id: BytesN<32>,
        by: Address,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<CircleEnrollment, Error> =
                (|| enrollment::cancel_underfilled(&env, circle_id, by))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn activate_circle(env: Env, circle_id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<CircleActivation, Error> =
                (|| lifecycle::activate(&env, circle_id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn claim_enrollment_refund(env: Env, id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<EnrollmentRefund, Error> = (|| enrollment_refund::claim(&env, id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn pay_installment(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        period: u32,
        amount: i128,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<PaymentReceipt, Error> =
                (|| payment::pay(&env, id, enrollment_id, period, amount))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn pay_arrears(
        env: Env,
        id: BytesN<32>,
        enrollment_id: BytesN<32>,
        amount: i128,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<ArrearsPayment, Error> =
                (|| payment::pay_arrears(&env, id, enrollment_id, amount))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn process_arrears(env: Env, enrollment_id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<ArrearsState, Error> = (|| arrears::process(&env, enrollment_id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn complete_enrollment(env: Env, id: BytesN<32>) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<Enrollment, Error> = (|| payment::complete(&env, id))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn top_up(env: Env, id: BytesN<32>, amount: i128) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<ReserveTopUp, Error> = (|| reserve::top_up(&env, id, amount))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
    }
    pub fn create_circle(
        env: Env,
        id: BytesN<32>,
        request: CircleRequest,
    ) -> Result<Val, soroban_sdk::Error> {
        let boundary_result: Result<Val, Error> = (|| {
            let boundary_env = env.clone();
            let result: Result<Circle, Error> = (|| circle::create(&env, id, request))();
            result.map(|value| value.into_val(&boundary_env))
        })();
        boundary_result.map_err(Into::into)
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

impl soroban_sdk::TryFromVal<Env, ReadRequest> for Val {
    type Error = soroban_sdk::ConversionError;
    fn try_from_val(env: &Env, request: &ReadRequest) -> Result<Self, Self::Error> {
        match request {
            ReadRequest::LoanManagerAddress => {
                Ok((40u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::FundingStatus(a0) => Ok((
                0u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::RefundBatch(a0) => Ok((
                1u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::RefundAssignment(a0) => Ok((
                2u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::DefaultRefundReceipt(a0) => Ok((
                3u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::RefundBatchItem(a0, a1) => Ok((
                4u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::Loan(a0) => Ok((
                5u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::InterestCharge(a0, a1) => Ok((
                6u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::LoanRepayment(a0) => Ok((
                7u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::DefaultRecord(a0) => Ok((
                8u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::DefaultCount => {
                Ok((9u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::DefaultAt(a0) => Ok((
                10u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Payout(a0, a1) => Ok((
                11u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::CircleCount => {
                Ok((12u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::CircleAt(a0) => Ok((
                13u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::DueCount(a0) => Ok((
                14u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::DueCircle(a0, a1) => Ok((
                15u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::FundingGroup(a0) => Ok((
                16u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::CircleFunding(a0, a1) => Ok((
                17u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::Operator => {
                Ok((18u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::Roles => Ok((19u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env)),
            ReadRequest::Handover(a0) => Ok((
                20u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::PendingHandover => {
                Ok((21u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::EnrollmentPaused => {
                Ok((22u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::Assessment(a0) => Ok((
                23u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::EligibleAssessment(a0) => Ok((
                24u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Enrollment(a0) => Ok((
                25u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::MemberProfile(a0) => Ok((
                26u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::CircleEnrollment(a0) => Ok((
                27u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::CircleActivation(a0) => Ok((
                28u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::EnrollmentRefund(a0) => Ok((
                29u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::PaymentReceipt(a0) => Ok((
                30u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Obligation(a0, a1) => Ok((
                31u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            ReadRequest::ArrearsPayment(a0) => Ok((
                32u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Arrears(a0) => Ok((
                33u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Asset => Ok((34u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env)),
            ReadRequest::ReserveAddress => {
                Ok((35u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::Accounting => {
                Ok((36u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::Custody => {
                Ok((37u32, Val::VOID.to_val(), Val::VOID.to_val()).into_val(env))
            }
            ReadRequest::TopUpReceipt(a0) => Ok((
                38u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            ReadRequest::Circle(a0) => Ok((
                39u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
        }
    }
}

impl soroban_sdk::TryFromVal<Env, MaintenanceRequest> for Val {
    type Error = soroban_sdk::ConversionError;
    fn try_from_val(env: &Env, request: &MaintenanceRequest) -> Result<Self, Self::Error> {
        match request {
            MaintenanceRequest::ExtendGroup(a0, a1) => Ok((
                0u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            MaintenanceRequest::ExtendCircleIndex(a0) => Ok((
                1u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendPayout(a0, a1) => Ok((
                2u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            MaintenanceRequest::ExtendDefault(a0) => Ok((
                3u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendDefaultIndex(a0) => Ok((
                4u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendLoan(a0) => Ok((
                5u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendInterest(a0, a1) => Ok((
                6u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            MaintenanceRequest::ExtendLoanRepayment(a0) => Ok((
                7u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendRefundBatch(a0) => Ok((
                8u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendDefaultRefund(a0, a1) => Ok((
                9u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            MaintenanceRequest::ExtendHandover(a0) => Ok((
                10u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendAssessment(a0) => Ok((
                11u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendActivation(a0) => Ok((
                12u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendEnrollmentRefund(a0) => Ok((
                13u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendPayment(a0) => Ok((
                14u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendObligation(a0, a1) => Ok((
                15u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                {
                    let v: Val = a1.into_val(env);
                    v
                },
            )
                .into_val(env)),
            MaintenanceRequest::ExtendArrears(a0) => Ok((
                16u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendEnrollment(a0) => Ok((
                17u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendTopUp(a0) => Ok((
                18u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
            MaintenanceRequest::ExtendCircle(a0) => Ok((
                19u32,
                {
                    let v: Val = a0.into_val(env);
                    v
                },
                Val::VOID.to_val(),
            )
                .into_val(env)),
        }
    }
}

#[cfg(test)]
mod lifecycle_test;
