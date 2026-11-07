//! Original-period member obligations, independent of payment request receipts.
use soroban_sdk::{contracttype, BytesN, Env};

use crate::{circle, enrollment, schedule, Error};

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Obligation {
    pub enrollment_id: BytesN<32>,
    pub period: u32,
    // Net scheduled member principal; promised discounts are never borrower debt.
    pub principal_due: i128,
    pub service_fee_due: i128,
    pub promised_discount: i128,
    pub principal_paid: i128,
    pub service_fee_paid: i128,
    pub actual_cash_paid: i128,
    pub principal_covered: i128,
    pub principal_recovered: i128,
    // Noncash pre-payout default replacement, never a member payment.
    pub principal_replaced: i128,
    pub discount_funded: i128,
    pub fee_waived: i128,
    // Unpaid due fee extinguished against actual default-refund credit once.
    pub fee_offset: i128,
    // Outstanding, already posted service-fee receivable.
    pub fee_recorded: i128,
    pub escrow_principal: i128,
    pub escrow_fee: i128,
    pub discount_pending: bool,
    // Scheduled deadline aggregate cleanup is separate from payment receipts.
    pub deadline_cleared: bool,
}}

impl Obligation {
    pub fn remaining_principal(&self) -> Result<i128, Error> {
        subtract(
            subtract(self.principal_due, self.principal_paid)?,
            self.principal_replaced,
        )
    }

    pub fn remaining_fee(&self) -> Result<i128, Error> {
        subtract(
            subtract(self.service_fee_due, self.fee_waived)?,
            add(self.service_fee_paid, self.fee_offset)?,
        )
    }

    pub fn remaining(&self) -> Result<i128, Error> {
        add(self.remaining_principal()?, self.remaining_fee()?)
    }

    // Cumulative proportional allocation makes splitting requests rounding-neutral.
    // Principal rounds down cumulatively; the fee receives the residual atom.
    pub fn allocate(&mut self, amount: i128) -> Result<(i128, i128), Error> {
        if amount <= 0 || amount > self.remaining()? {
            return Err(Error::InvalidAmount);
        }
        if self.fee_waived != 0 || self.fee_offset != 0 || self.principal_replaced != 0 {
            // Converted/default allocation has its own principal-first route.
            return Err(Error::DeadlineProcessingRequired);
        }
        let total_due = add(self.principal_due, self.service_fee_due)?;
        let cash = add(self.actual_cash_paid, amount)?;
        let principal = cash
            .checked_mul(self.principal_due)
            .ok_or(Error::ArithmeticOverflow)?
            / total_due;
        let principal_delta = subtract(principal, self.principal_paid)?;
        let fee_delta = subtract(amount, principal_delta)?;
        self.actual_cash_paid = cash;
        self.principal_paid = principal;
        self.service_fee_paid = add(self.service_fee_paid, fee_delta)?;
        self.fee_recorded -= core::cmp::min(self.fee_recorded, fee_delta);
        self.validate()?;
        Ok((principal_delta, fee_delta))
    }

    pub fn validate(&self) -> Result<(), Error> {
        if [
            self.principal_due,
            self.service_fee_due,
            self.promised_discount,
            self.principal_paid,
            self.service_fee_paid,
            self.actual_cash_paid,
            self.principal_covered,
            self.principal_recovered,
            self.principal_replaced,
            self.discount_funded,
            self.fee_waived,
            self.fee_offset,
            self.fee_recorded,
            self.escrow_principal,
            self.escrow_fee,
        ]
        .iter()
        .any(|value| *value < 0)
            || add(self.principal_paid, self.principal_replaced)? > self.principal_due
            || add(
                add(self.service_fee_paid, self.fee_waived)?,
                self.fee_offset,
            )? > self.service_fee_due
            || self.principal_recovered > self.principal_covered
            || self.discount_funded > self.promised_discount
            || self.fee_recorded > self.remaining_fee()?
            || self.escrow_principal > self.principal_paid
            || self.escrow_fee > self.service_fee_paid
            || self.actual_cash_paid != add(self.principal_paid, self.service_fee_paid)?
        {
            return Err(Error::AccountingInvariant);
        }
        Ok(())
    }
}

#[contracttype]
#[derive(Clone)]
enum StorageKey {
    Obligation(BytesN<32>, u32),
}

pub fn get(env: &Env, enrollment_id: BytesN<32>, period: u32) -> Result<Obligation, Error> {
    if let Some(value) = env
        .storage()
        .persistent()
        .get(&StorageKey::Obligation(enrollment_id.clone(), period))
    {
        return Ok(value);
    }
    let record = enrollment::get(env, enrollment_id.clone())?;
    let circle = circle::get(env, record.request.circle_id)?;
    let terms = circle
        .slots
        .get(record.request.slot - 1)
        .ok_or(Error::InvalidSlot)?;
    let scheduled = schedule::installment_from_terms(&terms, period)?;
    Ok(Obligation {
        enrollment_id,
        period,
        principal_due: subtract(scheduled.base_amount, scheduled.reward_amount)?,
        service_fee_due: scheduled.fee_amount,
        promised_discount: scheduled.reward_amount,
        principal_paid: 0,
        service_fee_paid: 0,
        actual_cash_paid: 0,
        principal_covered: 0,
        principal_recovered: 0,
        principal_replaced: 0,
        discount_funded: 0,
        fee_waived: 0,
        fee_offset: 0,
        fee_recorded: 0,
        escrow_principal: 0,
        escrow_fee: 0,
        discount_pending: false,
        deadline_cleared: false,
    })
}

pub(crate) fn save(env: &Env, obligation: &Obligation) -> Result<(), Error> {
    obligation.validate()?;
    let key = StorageKey::Obligation(obligation.enrollment_id.clone(), obligation.period);
    env.storage().persistent().set(&key, obligation);
    extend(env, &key);
    Ok(())
}

pub fn maintain(env: &Env, enrollment_id: BytesN<32>, period: u32) -> Result<(), Error> {
    let key = StorageKey::Obligation(enrollment_id.clone(), period);
    // Unmaterialized zero-payment obligations are derived, not missing history.
    get(env, enrollment_id.clone(), period)?;
    if env.storage().persistent().has(&key) {
        extend(env, &key);
    }
    enrollment::maintain(env, enrollment_id)
}

fn extend(env: &Env, key: &StorageKey) {
    let target = env.storage().max_ttl();
    env.storage()
        .persistent()
        .extend_ttl(key, target / 2, target);
}

fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::ArithmeticOverflow)
}
fn subtract(a: i128, b: i128) -> Result<i128, Error> {
    let value = a.checked_sub(b).ok_or(Error::ArithmeticOverflow)?;
    if value < 0 {
        return Err(Error::AccountingInvariant);
    }
    Ok(value)
}
