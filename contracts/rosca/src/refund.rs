//! Arithmetic-only quote for default before a member receives their payout.
//!
//! Inputs are caller-supplied totals, not proof of payment or refund eligibility.
//! This module does not settle a refund, check reserve availability, authorize
//! callers, or create debt. A post-payout default has no such refund path.

use soroban_sdk::contracttype;

use crate::Error;

/// Seven-decimal USDC atomic-unit amounts for a pre-payout default refund.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefundQuote {
    pub paid_contributions: i128,
    pub service_fees: i128,
    pub penalties: i128,
    pub daily_fees: i128,
    pub total_charges: i128,
    pub refund_due: i128,
    pub charges_exceed_credit: i128,
}

/// Start refund credit with the member's actual installment cash, including
/// any embedded service-fee component. Exclude pool advances, discount
/// subsidies, and reserve top-ups; a discount only reduces the member's pay-in.
///
/// Deductible charges must exclude charges already settled separately, so the
/// caller cannot deduct the same charge twice. Any excess is a calculation
/// result only; this quote does not establish a collectible debt.
pub fn quote(
    paid_contributions: i128,
    service_fees: i128,
    penalties: i128,
    daily_fees: i128,
) -> Result<RefundQuote, Error> {
    if [paid_contributions, service_fees, penalties, daily_fees]
        .iter()
        .any(|amount| *amount < 0)
    {
        return Err(Error::InvalidAmount);
    }

    let total_charges = service_fees
        .checked_add(penalties)
        .and_then(|charges| charges.checked_add(daily_fees))
        .ok_or(Error::ArithmeticOverflow)?;
    let (refund_due, charges_exceed_credit) = if paid_contributions >= total_charges {
        (
            paid_contributions
                .checked_sub(total_charges)
                .ok_or(Error::ArithmeticOverflow)?,
            0,
        )
    } else {
        (
            0,
            total_charges
                .checked_sub(paid_contributions)
                .ok_or(Error::ArithmeticOverflow)?,
        )
    };

    Ok(RefundQuote {
        paid_contributions,
        service_fees,
        penalties,
        daily_fees,
        total_charges,
        refund_due,
        charges_exceed_credit,
    })
}
