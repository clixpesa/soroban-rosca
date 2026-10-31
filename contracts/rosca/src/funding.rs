use soroban_sdk::contracttype;

use crate::{schedule, Error};

/// Read-only postings for a fully paid regular installment.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentFunding {
    pub member_payment: i128,
    pub payout_funding: i128,
    pub fee_to_pool: i128,
    pub reward_from_pool: i128,
}

/// Read-only postings for complete pool coverage of an unpaid installment.
/// Receivables are noncash assets, never additional spendable reserve.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoverageFunding {
    pub reserve_required: i128,
    pub payout_funding: i128,
    pub advance_receivable: i128,
    pub fee_receivable: i128,
    pub reward_subsidy: i128,
    pub member_debt: i128,
}

/// Alternative funding paths for one period; they must never both fund it.
/// This quote does not establish payment/default status or create refund credit.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FundingQuote {
    pub period: u32,
    pub payment: PaymentFunding,
    pub coverage: CoverageFunding,
}

pub fn quote(
    duration_months: u32,
    payout_amount: i128,
    slot: u32,
    period: u32,
) -> Result<FundingQuote, Error> {
    let installment = schedule::installment(duration_months, payout_amount, slot, period)?;

    // All components are bounded by the validated terms. Coverage uses the
    // same base payout funding as a member payment; it does not collect a fee.
    // A discount is a pool subsidy, not extra debt or a second reward transfer.
    Ok(FundingQuote {
        period,
        payment: PaymentFunding {
            member_payment: installment.member_amount,
            payout_funding: installment.base_amount,
            fee_to_pool: installment.fee_amount,
            reward_from_pool: installment.reward_amount,
        },
        coverage: CoverageFunding {
            reserve_required: installment.base_amount,
            payout_funding: installment.base_amount,
            advance_receivable: installment.base_amount - installment.reward_amount,
            fee_receivable: installment.fee_amount,
            reward_subsidy: installment.reward_amount,
            member_debt: installment.member_amount,
        },
    })
}
