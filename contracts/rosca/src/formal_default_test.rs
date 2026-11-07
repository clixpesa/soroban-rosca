use super::*;
use crate::test::{Fixture, UNIT};
use soroban_sdk::testutils::Ledger as _;

fn prepared() -> (Fixture, BytesN<32>, u64) {
    let fixture = Fixture::new();
    fixture.join(2, 20);
    let (_, member) = fixture.join(3, 30);
    fixture.join(4, 40);
    fixture.join(5, 50);
    fixture.client().contribute(&member, &1);
    let circle = fixture.client().circle(&fixture.circle);
    fixture
        .env
        .ledger()
        .set_timestamp(circle.calendar.join_cutoff);
    fixture.client().activate_circle(&fixture.circle);
    let cutoff =
        circle.calendar.rounds.get(1).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    (fixture, member, cutoff)
}

#[test]
fn pre_payout_default_keeps_paid_fees_in_credit_and_waives_only_future_unpaid_fees() {
    let (fixture, enrollment, cutoff) = prepared();
    fixture.env.ledger().set_timestamp(cutoff);
    fixture.env.as_contract(&fixture.contract, || {
        assert!(catch_up(&fixture.env, enrollment.clone())
            .unwrap()
            .is_none());
    });
    fixture.env.ledger().set_timestamp(cutoff + 1);
    fixture.env.as_contract(&fixture.contract, || {
        let snapshot = catch_up(&fixture.env, enrollment.clone()).unwrap().unwrap();
        assert!(snapshot.pre_payout);
        assert_eq!(snapshot.default_at, cutoff);
        assert_eq!(snapshot.principal, 0);
        assert_eq!(snapshot.replaced_principal, 150 * UNIT);
        assert_eq!(snapshot.actual_cash_credit, 321_000_000);
        assert_eq!(snapshot.waived_service_fees, 21_000_000);
        assert_eq!(snapshot.service_fee_offsets, 84_000_000);
        assert_eq!(snapshot.penalty_offsets, 28_890_000);
        assert_eq!(snapshot.daily_fee_offsets, 192_600_000);
        assert_eq!(snapshot.refund_amount, 15_510_000);
        assert_eq!(snapshot.retained_service_fees, 0);
        assert_eq!(snapshot.retained_penalties, 0);
        assert_eq!(snapshot.retained_daily_fees, 0);
        let remaining = obligation::get(&fixture.env, enrollment.clone(), 6).unwrap();
        assert_eq!(remaining.service_fee_paid, 0);
        assert_eq!(remaining.fee_waived, 21_000_000);
        assert_eq!(remaining.principal_replaced, 30 * UNIT);
        assert_eq!(remaining.remaining(), Ok(0));
        assert_eq!(remaining.actual_cash_paid, 0);
        let history = enrollment::get(&fixture.env, enrollment.clone()).unwrap();
        assert_eq!(history.actual_member_paid, 321_000_000);
        assert!(!history.completed);
        assert_eq!(count(&fixture.env), 1);
        assert_eq!(at(&fixture.env, 0), Ok(enrollment.clone()));
        assert_eq!(
            catch_up(&fixture.env, enrollment.clone()).unwrap(),
            Some(snapshot)
        );
        assert_eq!(count(&fixture.env), 1);
    });
}

#[test]
fn delayed_default_keeps_scheduled_cutoff_balances_and_fixed_refund() {
    let (fixture, enrollment, cutoff) = prepared();
    fixture
        .env
        .ledger()
        .set_timestamp(cutoff + 180 * arrears::DAY_SECONDS);
    fixture.env.as_contract(&fixture.contract, || {
        let snapshot = catch_up(&fixture.env, enrollment.clone()).unwrap().unwrap();
        assert_eq!(snapshot.default_at, cutoff);
        assert_eq!(snapshot.refund_amount, 15_510_000);
        assert_eq!(snapshot.waived_service_fees, 21_000_000);
        assert_eq!(snapshot.replaced_principal, 150 * UNIT);
        let state = arrears::get(&fixture.env, enrollment.clone()).unwrap();
        assert!(state.default_finalized);
        assert_eq!(state.episodes.last().unwrap().daily_days, 30);
        assert_eq!(state.episodes.last().unwrap().penalty_assessments, 2);
        let before = reserve::accounting(&fixture.env).unwrap();
        assert_eq!(before.fees_collected, 21_000_000);
        assert_eq!(before.controlled_cash, 321_000_000);
        // Neither offsets nor foregone future fees are collected cash income.
        assert_eq!(before.unpaid_fee_receivable, 0);
    });
}

#[test]
fn excess_pre_payout_charges_are_retained_without_invented_principal() {
    let fixture = Fixture::new();
    fixture.join(2, 20);
    let (_, enrollment) = fixture.join(3, 30);
    fixture.join(4, 40);
    fixture.join(5, 50);
    let circle = fixture.client().circle(&fixture.circle);
    fixture
        .env
        .ledger()
        .set_timestamp(circle.calendar.join_cutoff);
    fixture.client().activate_circle(&fixture.circle);
    let cutoff =
        circle.calendar.rounds.get(0).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    fixture.env.ledger().set_timestamp(cutoff + 1);
    fixture.env.as_contract(&fixture.contract, || {
        let snapshot = catch_up(&fixture.env, enrollment.clone()).unwrap().unwrap();
        assert_eq!(snapshot.refund_amount, 0);
        assert_eq!(snapshot.principal, 0);
        assert_eq!(snapshot.replaced_principal, 180 * UNIT);
        assert_eq!(snapshot.actual_cash_credit, 0);
        assert!(snapshot.retained_penalties > 0);
        assert!(snapshot.retained_daily_fees > 0);
        assert!(snapshot.retained_service_fees > 0);
        assert!(arrears::blocked(&fixture.env, enrollment).unwrap());
    });
}

#[test]
fn delayed_mandatory_cancellation_does_not_create_default_debt() {
    let fixture = Fixture::new();
    let (_, enrollment) = fixture.join(3, 30);
    fixture.client().contribute(&enrollment, &1);
    let circle = fixture.client().circle(&fixture.circle);
    let delayed =
        circle.calendar.rounds.get(0).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS + 1;
    fixture.env.ledger().set_timestamp(delayed);
    fixture.env.as_contract(&fixture.contract, || {
        assert!(catch_up(&fixture.env, enrollment.clone())
            .unwrap()
            .is_none());
        assert_eq!(count(&fixture.env), 0);
        let member = enrollment::get(&fixture.env, enrollment).unwrap();
        assert_eq!(member.refundable_paid, 321_000_000);
        assert_eq!(
            reserve::accounting(&fixture.env)
                .unwrap()
                .refund_reserved_cash,
            321_000_000
        );
    });
}

#[test]
fn actual_member_payout_converts_remaining_principal_once_without_paid_fees() {
    let fixture = Fixture::new();
    let enrollment = fixture.viable();
    fixture.client().contribute(&enrollment, &1);
    let circle = fixture.client().circle(&fixture.circle);
    fixture.time(circle.calendar.join_cutoff);
    fixture.client().activate_circle(&fixture.circle);
    fixture.client().top_up(&fixture.id(90), &(500 * UNIT));
    let second = circle.calendar.rounds.get(1).unwrap();
    fixture.time(second.contribution_deadline + 1);
    fixture
        .client()
        .discover_group(&second.contribution_deadline, &1);
    fixture
        .client()
        .fund_group_circle(&second.contribution_deadline, &0);
    fixture.ready_refunds(second.contribution_deadline);
    fixture.time(second.payout_at);
    let paid = fixture.client().execute_payout(&fixture.circle, &2);
    assert!(paid.recipient.is_some());
    let cutoff = second.contribution_deadline + arrears::DEFAULT_SECONDS;
    fixture.time(cutoff + 1);
    fixture.env.as_contract(&fixture.contract, || {
        let snapshot = catch_up(&fixture.env, enrollment.clone()).unwrap().unwrap();
        assert!(!snapshot.pre_payout);
        assert_eq!(snapshot.principal, 150 * UNIT);
        assert_eq!(snapshot.actual_cash_credit, 33 * UNIT);
        assert_eq!(snapshot.replaced_principal, 0);
        assert_eq!(snapshot.refund_amount, 0);
        assert_eq!(snapshot.waived_service_fees, 3 * UNIT);
        assert_eq!(snapshot.reclassified_advances, 0);
        assert_eq!(snapshot.service_fee_offsets, 0);
        assert_eq!(snapshot.penalty_offsets, 0);
        assert_eq!(snapshot.daily_fee_offsets, 0);
        // Actual coverage of this already-recognized original principal does
        // not add another borrower principal balance at conversion.
        assert_eq!(
            obligation::get(&fixture.env, enrollment, 2)
                .unwrap()
                .principal_covered,
            30 * UNIT
        );
    });
}

#[test]
fn delayed_payout_catches_formal_default_before_selecting_original_member() {
    let fixture = Fixture::new();
    let enrollment = fixture.viable();
    let member = fixture.client().enrollment(&enrollment).request.member;
    let circle = fixture.client().circle(&fixture.circle);
    fixture.time(circle.calendar.join_cutoff);
    fixture.client().activate_circle(&fixture.circle);
    fixture.client().top_up(&fixture.id(90), &(500 * UNIT));
    let original_member_balance = fixture.balance(&member);
    let cutoff =
        circle.calendar.rounds.get(0).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    fixture.time(cutoff + 1);
    let second = circle.calendar.rounds.get(1).unwrap();
    fixture
        .client()
        .discover_group(&second.contribution_deadline, &1);
    fixture
        .client()
        .fund_group_circle(&second.contribution_deadline, &0);
    fixture.ready_refunds(second.contribution_deadline);
    let settlement = fixture.client().execute_payout(&fixture.circle, &2);
    assert_eq!(settlement.recipient, None);
    assert_eq!(settlement.scheduled_at, second.payout_at);
    assert_eq!(settlement.executed_at, cutoff + 1);
    assert_eq!(fixture.balance(&member), original_member_balance);
    let snapshot = fixture.env.as_contract(&fixture.contract, || {
        get(&fixture.env, enrollment.clone()).unwrap()
    });
    assert!(snapshot.pre_payout);
    assert_eq!(snapshot.principal, 0);
    assert_eq!(snapshot.replaced_principal, 180 * UNIT);
    assert_eq!(fixture.client().accounting().advance_receivable, 0);
    assert_eq!(
        fixture.client().execute_payout(&fixture.circle, &2),
        settlement
    );
    // A later group's coverage funds the same original obligation, without a
    // new borrower principal or another advance receivable after replacement.
    let later = circle.calendar.rounds.get(3).unwrap();
    fixture.time(later.contribution_deadline + 1);
    fixture
        .client()
        .discover_group(&later.contribution_deadline, &1);
    fixture
        .client()
        .fund_group_circle(&later.contribution_deadline, &0);
    fixture.ready_refunds(later.contribution_deadline);
    let covered = fixture.client().obligation(&enrollment, &4);
    assert_eq!(covered.principal_covered, 30 * UNIT);
    assert_eq!(covered.principal_replaced, 30 * UNIT);
    assert_eq!(covered.remaining_principal(), Ok(0));
    assert_eq!(fixture.client().accounting().advance_receivable, 0);
    assert_eq!(
        fixture
            .env
            .as_contract(&fixture.contract, || get(&fixture.env, enrollment).unwrap()),
        snapshot
    );
}

#[test]
fn pool_replacement_and_refund_offsets_do_not_grant_member_completion() {
    let (fixture, enrollment, cutoff) = prepared();
    fixture.time(cutoff + 1);
    fixture.env.as_contract(&fixture.contract, || {
        catch_up(&fixture.env, enrollment.clone()).unwrap().unwrap();
        for period in 1..=6 {
            assert_eq!(
                obligation::get(&fixture.env, enrollment.clone(), period)
                    .unwrap()
                    .remaining(),
                Ok(0)
            );
        }
        assert_eq!(
            arrears::outstanding(&arrears::get(&fixture.env, enrollment.clone()).unwrap()),
            Ok(0)
        );
    });
    assert_eq!(
        fixture.client().try_complete_enrollment(&enrollment),
        Err(Ok(Error::InstallmentsOutstanding))
    );
    let record = fixture.client().enrollment(&enrollment);
    assert!(!record.completed);
    assert_eq!(
        fixture
            .client()
            .member_profile(&record.request.member)
            .completed_circles,
        0
    );
}
