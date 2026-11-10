//! Exact budget and boundary checks for the opt-in Testnet rehearsal artifact.
use super::*;

#[test]
fn regular_payout_grid_remains_unchanged() {
    assert_eq!(MIN_PAYOUT, 180 * USDC_SCALE);
    assert_eq!(MAX_PAYOUT, 24_000 * USDC_SCALE);
    assert_eq!(PAYOUT_STEP, 60 * USDC_SCALE);
    for duration in [6, 10, 12] {
        for payout in [MIN_PAYOUT, MIN_PAYOUT + PAYOUT_STEP, MAX_PAYOUT] {
            assert!(terms(duration, payout, duration).is_ok());
        }
        for payout in [
            0,
            60 * USDC_SCALE,
            120 * USDC_SCALE,
            MIN_PAYOUT - 1,
            MIN_PAYOUT + 1,
            MAX_PAYOUT + PAYOUT_STEP,
        ] {
            assert_eq!(terms(duration, payout, 2), Err(Error::InvalidPayout));
        }
    }
}

#[cfg(not(feature = "testnet-rehearsal"))]
#[test]
fn ordinary_release_rejects_rehearsal_payout() {
    for duration in [6, 10, 12] {
        assert_eq!(
            terms(duration, 18 * USDC_SCALE, 2),
            Err(Error::InvalidPayout)
        );
    }
}

#[cfg(feature = "testnet-rehearsal")]
#[test]
fn rehearsal_accepts_only_exact_eighteen_for_six_months() {
    for payout in [
        1,
        17 * USDC_SCALE,
        18 * USDC_SCALE - 1,
        18 * USDC_SCALE + 1,
        19 * USDC_SCALE,
        20 * USDC_SCALE,
    ] {
        assert_eq!(terms(6, payout, 2), Err(Error::InvalidPayout));
    }
    for duration in [10, 12] {
        assert_eq!(
            terms(duration, 18 * USDC_SCALE, 2),
            Err(Error::InvalidPayout)
        );
    }
    assert_eq!(terms(6, 18 * USDC_SCALE, 0), Err(Error::InvalidSlot));
    assert_eq!(terms(6, 18 * USDC_SCALE, 7), Err(Error::InvalidSlot));
    assert_eq!(terms(5, 18 * USDC_SCALE, 2), Err(Error::InvalidDuration));
}

#[cfg(feature = "testnet-rehearsal")]
#[test]
fn rehearsal_member_schedules_reconcile_within_twenty_usdc() {
    let env = Env::default();
    let payout = 18 * USDC_SCALE;
    // Atomic units: (slot, full fees, full discounts, full member payment).
    let expected = [
        (2, 18_000_000, 0, 198_000_000),
        (3, 12_600_000, 0, 192_600_000),
        (4, 0, 0, 180_000_000),
        (5, 0, 3_600_000, 176_400_000),
        (6, 0, 7_200_000, 172_800_000),
    ];
    for (slot, expected_fees, expected_rewards, expected_member) in expected {
        let slot_terms = terms(6, payout, slot).unwrap();
        assert_eq!(slot_terms.base_total, payout);
        assert_eq!(slot_terms.fee_total, expected_fees);
        assert_eq!(slot_terms.reward_total, expected_rewards);
        assert_eq!(slot_terms.member_total, expected_member);
        assert!(slot_terms.member_total <= 20 * USDC_SCALE);

        let installments = crate::schedule::schedule(&env, 6, payout, slot).unwrap();
        assert_eq!(installments.len(), 6);
        let (mut base, mut fees, mut rewards, mut member) = (0, 0, 0, 0);
        for installment in installments.iter() {
            assert_eq!(installment.base_amount, 3 * USDC_SCALE);
            assert_eq!(installment.fee_amount, expected_fees / 6);
            assert_eq!(installment.reward_amount, expected_rewards / 6);
            assert_eq!(installment.member_amount, expected_member / 6);
            assert_eq!(
                installment.member_amount,
                installment.base_amount + installment.fee_amount - installment.reward_amount
            );
            base += installment.base_amount;
            fees += installment.fee_amount;
            rewards += installment.reward_amount;
            member += installment.member_amount;
        }
        assert_eq!(
            (base, fees, rewards, member),
            (payout, expected_fees, expected_rewards, expected_member)
        );
    }

    // The exception preserves the existing first-slot rate and launch catalogue.
    // Enrollment eligibility and pool-vacancy accounting remain separate guards.
    let first = terms(6, payout, 1).unwrap();
    assert_eq!(first.adjustment_bps, 1_400);
    assert_eq!(first.member_total, 205_200_000);
    let catalogue = launch_templates(&env);
    assert_eq!(catalogue.len(), 9);
    assert!(catalogue
        .iter()
        .all(|template| template.payout_amount >= MIN_PAYOUT));
}
