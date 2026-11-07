use crate::{
    test::{Fixture, UNIT},
    *,
};

#[test]
fn future_prepayment_is_not_available_to_an_earlier_group() {
    let f = Fixture::new();
    let id = f.viable();
    for byte in 2..=5 {
        f.client().contribute(&f.id(byte), &2);
    }
    let dates = f.dates();
    let r = dates.rounds.get(0).unwrap();
    f.time(r.contribution_deadline + 1);
    let g = f.client().discover_group(&r.contribution_deadline, &1);
    assert!(g.complete);
    assert_eq!(g.pool_required, 180 * UNIT);
    let g = f.client().fund_group_circle(&r.contribution_deadline, &0);
    assert_eq!(g.funded_circles, 0);
    assert!(f.client().accounting().payout_cash > 0);
    assert_eq!(f.client().obligation(&id, &1).principal_covered, 0);
    f.client().top_up(&f.id(40), &(180 * UNIT));
    let g = f.client().fund_group_circle(&r.contribution_deadline, &0);
    assert_eq!(g.pool_required, 0);
    assert_eq!(g.funded_circles, 1);
    let before = f.client().accounting();
    assert_eq!(before.advance_receivable, 119_400_0000);
    f.client().pay_arrears(&f.id(41), &id, &(33 * UNIT));
    let after = f.client().accounting();
    assert_eq!(before.payout_cash, after.payout_cash);
    assert_eq!(
        after.advance_receivable,
        before.advance_receivable - 30 * UNIT
    );
    assert_eq!(
        f.client().obligation(&id, &1).principal_recovered,
        30 * UNIT
    );
}
#[test]
fn all_registered_circles_are_discovered_before_funding() {
    let f = Fixture::new();
    f.viable();
    let second = f.id(50);
    f.client()
        .create_circle(&second, &f.client().circle(&f.circle).request);
    let deadline = f.dates().rounds.get(0).unwrap().contribution_deadline;
    f.time(deadline + 1);
    assert_eq!(f.client().due_count(&deadline), 2);
    let first = f.client().discover_group(&deadline, &1);
    assert!(!first.complete);
    assert_eq!(
        f.client().try_fund_group_circle(&deadline, &0),
        Err(Ok(Error::GroupIncomplete))
    );
    let full = f.client().discover_group(&deadline, &1);
    assert!(full.complete);
    assert_eq!(full.count, 2);
    assert_eq!(full.funded_circles, 1);
    assert_eq!(full.required, 180 * UNIT);
    assert!(f.client().circle_enrollment(&second).cancelled);
    assert_eq!(f.client().discover_group(&deadline, &1), full);
}
