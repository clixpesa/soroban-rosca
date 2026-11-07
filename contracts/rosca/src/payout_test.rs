use crate::{
    test::{Fixture, UNIT},
    *,
};
#[test]
fn vacancy_payout_is_one_internal_pool_recovery() {
    let f = Fixture::new();
    f.viable();
    let r = f.dates().rounds.get(0).unwrap();
    f.time(r.contribution_deadline + 1);
    f.client().discover_group(&r.contribution_deadline, &1);
    assert_eq!(
        f.client().try_execute_payout(&f.circle, &1),
        Err(Ok(Error::PayoutNotDue))
    );
    f.time(r.payout_at);
    assert_eq!(
        f.client().try_execute_payout(&f.circle, &1),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(60), &(180 * UNIT));
    f.client().fund_group_circle(&r.contribution_deadline, &0);
    f.ready_refunds(r.contribution_deadline);
    let before = f.client().accounting();
    let balance = f.balance(&f.contract);
    let p = f.client().execute_payout(&f.circle, &1);
    assert_eq!(p.recipient, None);
    assert_eq!(p.amount, 180 * UNIT);
    let after = f.client().accounting();
    assert_eq!(before.controlled_cash, after.controlled_cash);
    assert_eq!(before.payout_cash - after.payout_cash, 180 * UNIT);
    assert_eq!(f.balance(&f.contract), balance);
    assert_eq!(f.client().execute_payout(&f.circle, &1), p);
    assert_eq!(f.client().accounting(), after);
}
#[test]
fn member_payout_transfers_once_with_original_dates() {
    let f = Fixture::new();
    let id = f.viable();
    f.client().top_up(&f.id(60), &(500 * UNIT));
    let r = f.dates().rounds.get(1).unwrap();
    f.time(r.contribution_deadline + 1);
    f.client().discover_group(&r.contribution_deadline, &1);
    f.client().fund_group_circle(&r.contribution_deadline, &0);
    f.ready_refunds(r.contribution_deadline);
    let member = f.client().enrollment(&id).request.member;
    let before = f.balance(&member);
    f.time(r.payout_at + 100);
    let p = f.client().execute_payout(&f.circle, &2);
    assert_eq!(p.recipient, Some(member.clone()));
    assert_eq!(p.scheduled_at, r.payout_at);
    assert_eq!(p.executed_at, r.payout_at + 100);
    assert_eq!(f.balance(&member), before + 180 * UNIT);
    f.client().execute_payout(&f.circle, &2);
    assert_eq!(f.balance(&member), before + 180 * UNIT);
    assert_eq!(f.client().custody().backing_shortfall, 0);
}
