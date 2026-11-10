use soroban_sdk::{Env, Vec};

use crate::Error;

pub const USDC_SCALE: i128 = 10_000_000;
pub const MIN_PAYOUT: i128 = 180 * USDC_SCALE;
pub const MAX_PAYOUT: i128 = 24_000 * USDC_SCALE;
pub const PAYOUT_STEP: i128 = 60 * USDC_SCALE;
pub const BASIS_POINTS: i128 = 10_000;

// Plan section 2.2: positive adjustments are fees; negative ones are pool-funded rewards.
const SIX_MONTH_BPS: [i32; 6] = [1_400, 1_000, 700, 0, -200, -400];
const TEN_MONTH_BPS: [i32; 10] = [1_500, 1_200, 900, 600, 300, 0, 0, -200, -400, -600];
const TWELVE_MONTH_BPS: [i32; 12] = [
    1_600, 1_400, 1_100, 700, 400, 100, 0, 0, -200, -400, -600, -800,
];

// Full-circle scheduled amounts, before any late/default charges.
// Rewards reduce the member's scheduled pay-in; they are not a second cash payment.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotTerms {
    pub duration_months: u32,
    pub slot: u32,
    pub payout_amount: i128,
    pub adjustment_bps: i32,
    pub base_total: i128,
    pub fee_total: i128,
    pub reward_total: i128,
    pub member_total: i128,
}}

// Launch catalogue entry only; dates, enrollment, and circle IDs are not assigned.
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CircleTemplate {
    pub duration_months: u32,
    pub payout_amount: i128,
}}

pub fn terms(duration_months: u32, payout_amount: i128, slot: u32) -> Result<SlotTerms, Error> {
    let rates: &[i32] = match duration_months {
        6 => &SIX_MONTH_BPS,
        10 => &TEN_MONTH_BPS,
        12 => &TWELVE_MONTH_BPS,
        _ => return Err(Error::InvalidDuration),
    };

    let regular_payout =
        (MIN_PAYOUT..=MAX_PAYOUT).contains(&payout_amount) && payout_amount % PAYOUT_STEP == 0;
    // The separately identified Testnet rehearsal artifact accepts one exact
    // six-month exception. Default builds retain the ordinary payout grid.
    let rehearsal_payout = cfg!(feature = "testnet-rehearsal")
        && duration_months == 6
        && payout_amount == 18 * USDC_SCALE;
    if !regular_payout && !rehearsal_payout {
        return Err(Error::InvalidPayout);
    }
    if slot == 0 || slot > duration_months {
        return Err(Error::InvalidSlot);
    }

    // The duration and slot checks bound this index to the selected schedule.
    let adjustment_bps = rates[(slot - 1) as usize];
    // Ordinary payouts and the exact rehearsal amount are divisible by 10,000.
    // This full-circle calculation has no fractional atomic remainder.
    // The maximum payout and fixed rates also bound every operation within i128.
    let adjustment = payout_amount * i128::from(adjustment_bps) / BASIS_POINTS;
    let (fee_total, reward_total) = if adjustment >= 0 {
        (adjustment, 0)
    } else {
        (0, -adjustment)
    };

    Ok(SlotTerms {
        duration_months,
        slot,
        payout_amount,
        adjustment_bps,
        base_total: payout_amount,
        fee_total,
        reward_total,
        member_total: payout_amount + fee_total - reward_total,
    })
}

// Duration-major ordering: $180, $240, $300 for each of 6, 10, and 12 months.
pub fn launch_templates(env: &Env) -> Vec<CircleTemplate> {
    let mut templates = Vec::new(env);
    for duration_months in [6, 10, 12] {
        for payout_dollars in [180, 240, 300] {
            templates.push_back(CircleTemplate {
                duration_months,
                payout_amount: payout_dollars * USDC_SCALE,
            });
        }
    }
    templates
}

#[cfg(test)]
#[path = "rehearsal_test.rs"]
mod rehearsal_test;
