use soroban_sdk::{contracttype, Env, Vec};

use crate::{calendar::RoundDates, rules, Error, SlotTerms};

/// One scheduled contribution period, before any late/default charges.
/// The period identifies when payment is due; the member's slot identifies
/// their payout order and fee/reward rate. Both are numbered from one.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Installment {
    pub period: u32,
    pub base_amount: i128,
    pub fee_amount: i128,
    pub reward_amount: i128,
    pub member_amount: i128,
}

/// A stored circle's installment terms paired with its explicit round dates.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatedInstallment {
    pub installment: Installment,
    pub dates: RoundDates,
}

/// Allocate a nonnegative atomic-unit total across one-based periods.
/// The earliest `total % periods` periods receive one extra atomic unit.
/// Summing all periods reproduces the total exactly, without floating point.
pub fn allocate(total: i128, periods: u32, period: u32) -> Result<i128, Error> {
    if total < 0 {
        return Err(Error::InvalidAmount);
    }
    if periods == 0 || period == 0 || period > periods {
        return Err(Error::InvalidPeriod);
    }

    let count = i128::from(periods);
    let quotient = total / count;
    let remainder = total % count;
    // If count is one there is no remainder. Otherwise quotient < i128::MAX,
    // so adding this single atomic unit cannot overflow.
    Ok(quotient
        + if i128::from(period) <= remainder {
            1
        } else {
            0
        })
}

pub fn installment(
    duration_months: u32,
    payout_amount: i128,
    slot: u32,
    period: u32,
) -> Result<Installment, Error> {
    let terms = rules::terms(duration_months, payout_amount, slot)?;
    installment_from_terms(&terms, period)
}

/// Return all regular installments. Dates and payment status are not assigned.
pub fn schedule(
    env: &Env,
    duration_months: u32,
    payout_amount: i128,
    slot: u32,
) -> Result<Vec<Installment>, Error> {
    let terms = rules::terms(duration_months, payout_amount, slot)?;
    let mut installments = Vec::new(env);
    for period in 1..=terms.duration_months {
        installments.push_back(installment_from_terms(&terms, period)?);
    }
    Ok(installments)
}

pub(crate) fn installment_from_terms(terms: &SlotTerms, period: u32) -> Result<Installment, Error> {
    let base_amount = allocate(terms.base_total, terms.duration_months, period)?;
    let fee_amount = allocate(terms.fee_total, terms.duration_months, period)?;
    let reward_amount = allocate(terms.reward_total, terms.duration_months, period)?;
    // Validated payout bounds and fixed rates make this nonnegative and keep
    // the calculation within i128. Rewards reduce pay-in, not payout funding.
    let member_amount = base_amount + fee_amount - reward_amount;

    Ok(Installment {
        period,
        base_amount,
        fee_amount,
        reward_amount,
        member_amount,
    })
}
