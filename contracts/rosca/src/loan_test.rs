use crate::{
    test::{Fixture, UNIT},
    *,
};
fn post_payout() -> (Fixture, BytesN<32>, u64) {
    let f = Fixture::new();
    let id = f.viable();
    f.client().contribute(&id, &1);
    let dates = f.dates();
    f.time(dates.join_cutoff);
    f.client().activate_circle(&f.circle);
    f.client().top_up(&f.id(80), &(1000 * UNIT));
    let r = dates.rounds.get(1).unwrap();
    f.time(r.contribution_deadline + 1);
    f.client().discover_group(&r.contribution_deadline, &1);
    f.client().fund_group_circle(&r.contribution_deadline, &0);
    f.ready_refunds(r.contribution_deadline);
    f.time(r.payout_at);
    f.client().execute_payout(&f.circle, &2);
    let cutoff = r.contribution_deadline + arrears::DEFAULT_SECONDS;
    f.time(cutoff + 1);
    f.client().process_default(&id);
    (f, id, cutoff)
}
#[test]
fn principal_first_keeps_incurred_interest_and_recovers_only_actual_coverage() {
    let (f, id, cutoff) = post_payout();
    let l = f.client().process_loan(&id, &24);
    assert_eq!(l.principal, 150 * UNIT);
    assert_eq!(l.interest_owed, 6 * UNIT);
    let before = f.client().accounting();
    f.time(cutoff + 15 * 86400);
    let receipt = f.client().repay_loan(&f.id(81), &id, &(50 * UNIT));
    assert_eq!(receipt.principal, 50 * UNIT);
    assert_eq!(receipt.interest, 0);
    assert_eq!(receipt.service_fees, 0);
    let l = f.client().loan(&id);
    assert_eq!(l.principal, 100 * UNIT);
    assert_eq!(l.interest_owed, 6 * UNIT);
    let after = f.client().accounting();
    assert_eq!(
        after.advance_receivable,
        before.advance_receivable - 30 * UNIT
    );
    assert_eq!(after.payout_cash, before.payout_cash + 20 * UNIT);
    assert_eq!(after.pool_cash, before.pool_cash + 30 * UNIT);
    assert_eq!(f.client().repay_loan(&f.id(81), &id, &(50 * UNIT)), receipt);
    assert_eq!(f.client().accounting(), after);
    assert_eq!(
        f.client().try_repay_loan(&f.id(81), &id, &UNIT),
        Err(Ok(Error::PaymentConflict))
    );
    f.time(cutoff + 30 * 86400);
    let l = f.client().process_loan(&id, &24);
    assert_eq!(l.interest_owed, 10 * UNIT);
    assert_eq!(f.client().interest_charge(&id, &2).base, 100 * UNIT);
    assert_eq!(f.client().obligation(&id, &2).principal_paid, 30 * UNIT);
    assert_eq!(f.client().obligation(&id, &3).principal_paid, 20 * UNIT);
}
#[test]
fn loan_charges_keep_economic_order_and_gate_completion() {
    let (f, id, _) = post_payout();
    f.client().process_loan(&id, &24);
    f.client().repay_loan(&f.id(82), &id, &(150 * UNIT));
    assert_eq!(f.client().loan(&id).principal, 0);
    assert_eq!(
        f.client().try_complete_enrollment(&id),
        Err(Ok(Error::InstallmentsOutstanding))
    );
    // Oldest due retained service fee (December) predates conversion interest.
    let receipt = f.client().repay_loan(&f.id(83), &id, &UNIT);
    assert_eq!(receipt.service_fees, UNIT);
    assert_eq!(receipt.interest, 0);
    let mut charges = 0i128;
    f.env.as_contract(&f.contract, || {
        let c = circle::get(&f.env, f.circle.clone()).unwrap();
        for r in c.calendar.rounds.iter() {
            charges += obligation::get(&f.env, id.clone(), r.period)
                .unwrap()
                .remaining_fee()
                .unwrap();
        }
        charges += arrears::outstanding(&arrears::get(&f.env, id.clone()).unwrap()).unwrap();
        charges += loan::get(&f.env, id.clone()).unwrap().interest_owed;
    });
    let member = f.client().enrollment(&id).request.member;
    let profile = f.client().member_profile(&member);
    f.client().repay_loan(&f.id(84), &id, &charges);
    let finished = f.client().complete_enrollment(&id);
    assert!(finished.completed);
    assert_eq!(
        f.client().member_profile(&member).completed_circles,
        profile.completed_circles + 1
    );
    let before = f.client().accounting();
    assert_eq!(
        f.client().try_repay_loan(&f.id(85), &id, &1),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(f.client().accounting(), before);
}
#[test]
fn delayed_interest_catchup_and_split_principal_are_rounding_invariant() {
    let (a, aid, start) = post_payout();
    let (b, bid, _) = post_payout();
    a.time(start + 15 * 86400);
    b.time(start + 15 * 86400);
    a.client().repay_loan(&a.id(81), &aid, &(50 * UNIT));
    b.client().repay_loan(&b.id(81), &bid, &(20 * UNIT));
    b.client().repay_loan(&b.id(82), &bid, &(30 * UNIT));
    for days in [30, 60, 90] {
        a.time(start + days * 86400);
        a.client().process_loan(&aid, &24);
    }
    b.time(start + 90 * 86400);
    b.client().process_loan(&bid, &24);
    let x = a.client().loan(&aid);
    let y = b.client().loan(&bid);
    assert_eq!(x.principal, y.principal);
    assert_eq!(x.interest_owed, y.interest_owed);
    assert_eq!(x.interest_carry, y.interest_carry);
    assert_eq!(x.interest_owed, 18 * UNIT);
}
#[test]
fn charge_only_default_does_not_acquire_interest_principal() {
    let f = Fixture::new();
    let id = f.viable();
    let cutoff = f.dates().rounds.get(0).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    f.time(cutoff + 1);
    let d = f.client().process_default(&id);
    assert!(d.pre_payout);
    assert_eq!(d.principal, 0);
    let l = f.client().process_loan(&id, &24);
    assert_eq!(l.principal, 0);
    assert_eq!(l.interest_owed, 0);
    assert!(d.retained_service_fees + d.retained_penalties + d.retained_daily_fees > 0);
}

#[test]
fn fractional_atomic_interest_carries_across_period_batches() {
    let (f, id, start) = post_payout();
    f.client().repay_loan(&f.id(81), &id, &(150 * UNIT - 1));
    f.time(start + 24 * 30 * 86400);
    let l = f.client().process_loan(&id, &24);
    assert_eq!(l.principal, 1);
    assert_eq!(l.interest_owed, 6 * UNIT);
    assert_eq!(l.interest_carry, 96);
    f.time(start + 25 * 30 * 86400);
    let l = f.client().process_loan(&id, &24);
    assert_eq!(l.interest_owed, 6 * UNIT + 1);
    assert_eq!(l.interest_carry, 0);
}

#[test]
fn loan_manager_rejects_direct_origination_and_repayment() {
    let f = Fixture::new();
    f.env.set_auths(&[]);
    let manager = rosca_loans::LoanManagerClient::new(&f.env, &f.loans);
    assert!(manager
        .try_process(&f.id(220), &f.operator, &0, &1, &24)
        .is_err());
    assert!(manager.try_repay(&soroban_sdk::Val::VOID.to_val()).is_err());
    assert_eq!(manager.count(), 0);
    assert_eq!(f.client().loan_manager_address(), f.loans);
}

#[test]
fn failed_loan_transfer_rolls_back_manager_origination_interest_and_receipt() {
    let (f, id, _) = post_payout();
    let manager = rosca_loans::LoanManagerClient::new(&f.env, &f.loans);
    assert_eq!(manager.count(), 0);
    let before = f.client().accounting();
    let original = f.client().obligation(&id, &2);
    let member = f.client().enrollment(&id).request.member;
    let balance = f.balance(&member);
    crate::test::TestTokenClient::new(&f.env, &f.token).fail_after_debit(&true);
    assert!(f
        .client()
        .try_repay_loan(&f.id(221), &id, &(50 * UNIT))
        .is_err());
    assert_eq!(manager.count(), 0);
    assert_eq!(f.client().try_loan(&id), Err(Ok(Error::LoanNotFound)));
    assert_eq!(
        f.client().try_loan_repayment(&f.id(221)),
        Err(Ok(Error::PaymentNotFound))
    );
    assert_eq!(f.client().obligation(&id, &2), original);
    assert_eq!(f.client().accounting(), before);
    assert_eq!(f.balance(&member), balance);
    crate::test::TestTokenClient::new(&f.env, &f.token).fail_after_debit(&false);
    let receipt = f.client().repay_loan(&f.id(221), &id, &(50 * UNIT));
    let resources = f.env.cost_estimate().resources();
    extern crate std;
    std::println!("loan repayment resources: {resources:?}");
    assert!(resources.instructions <= 400_000_000);
    assert!(resources.mem_bytes <= 41_943_040);
    assert!(resources.memory_read_entries <= 400);
    assert!(resources.write_entries <= 200);
    assert!(resources.write_bytes <= 132_096);
    assert!(resources.contract_events_size_bytes <= 16_384);
    assert_eq!(manager.count(), 1);
    assert_eq!(f.client().loan(&id).principal, 100 * UNIT);
    assert_eq!(f.client().loan(&id).interest_owed, 6 * UNIT);
    assert_eq!(
        f.client().repay_loan(&f.id(221), &id, &(50 * UNIT)),
        receipt
    );
    assert_eq!(f.balance(&member), balance - 50 * UNIT);
}
