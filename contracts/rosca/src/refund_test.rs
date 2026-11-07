use crate::{
    test::{Fixture, UNIT},
    *,
};
fn finish(f: &Fixture, key: RefundBatchKey) -> RefundBatch {
    for _ in 0..1000 {
        let b = match &key {
            RefundBatchKey::Normal(deadline) => f.client().discover_refunds(deadline, &4),
            RefundBatchKey::Standalone(id) => f.client().discover_refund_only(id, &4),
        };
        if matches!(
            b.stage,
            RefundDiscoveryStage::Complete | RefundDiscoveryStage::NormalAvailable
        ) {
            return b;
        }
    }
    panic!("refund snapshot did not finish")
}
fn standalone() -> (Fixture, BytesN<32>, u64) {
    let f = Fixture::new();
    f.join(2, 2);
    f.join(3, 3);
    f.join(4, 4);
    let (_, id) = f.join(6, 6);
    for period in 1..=5 {
        f.client().contribute(&id, &period);
    }
    let cutoff = f.dates().rounds.get(5).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    f.time(f.dates().join_cutoff);
    f.client().activate_circle(&f.circle);
    f.time(cutoff + 1);
    (f, id, cutoff)
}
fn normal() -> (Fixture, BytesN<32>, u64) {
    let f = Fixture::new();
    f.join(2, 2);
    let (_, id) = f.join(3, 3);
    f.join(4, 4);
    f.join(5, 5);
    f.client().contribute(&id, &1);
    let cutoff = f.dates().rounds.get(1).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    f.time(cutoff + 1);
    (f, id, cutoff)
}
#[test]
fn standalone_discovers_unmaterialized_claims_and_requires_all_real_reserve() {
    let (f, id, cutoff) = standalone();
    assert_eq!(f.client().default_count(), 0);
    let key = RefundBatchKey::Standalone(f.id(90));
    let batch = finish(&f, key.clone());
    assert_eq!(batch.stage, RefundDiscoveryStage::Complete);
    assert_eq!(batch.planned_count, 1);
    assert_eq!(batch.required, 143_136_0000);
    let claim = f.client().default_record(&id);
    assert_eq!(claim.default_at, cutoff);
    assert_eq!(claim.refund_amount, batch.required);
    assert_eq!(f.client().refund_assignment(&id).batch, key);
    assert!(f.client().accounting().payout_cash > 0);
    let under = f.client().fund_refunds(&key);
    assert_eq!(under.reserved, 0);
    assert_eq!(
        f.client().try_settle_default_refund(&key, &0),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(91), &(batch.required - 1));
    f.client().fund_refunds(&key);
    assert_eq!(
        f.client().try_settle_default_refund(&key, &0),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(92), &1);
    let ready = f.client().fund_refunds(&key);
    assert_eq!(ready.reserved, batch.required);
    let member = f.client().enrollment(&id).request.member;
    let before = f.balance(&member);
    let receipt = f.client().settle_default_refund(&key, &0);
    assert_eq!(receipt.settled_at, cutoff + 1);
    assert_eq!(f.balance(&member), before + batch.required);
    assert_eq!(f.client().settle_default_refund(&key, &0), receipt);
    assert_eq!(f.balance(&member), before + batch.required);
    assert_eq!(f.client().custody().backing_shortfall, 0);
    let second = finish(&f, RefundBatchKey::Standalone(f.id(93)));
    assert_eq!(second.planned_count, 0);
    assert_eq!(f.client().default_record(&id), claim);
}
#[test]
fn available_normal_route_prevents_selective_standalone_assignment() {
    let (f, id, _) = normal();
    let key = RefundBatchKey::Standalone(f.id(90));
    let b = finish(&f, key);
    assert_eq!(b.stage, RefundDiscoveryStage::NormalAvailable);
    assert!(b.blocked_by_normal > 0);
    assert_eq!(b.planned_count, 0);
    assert_eq!(
        f.client().try_refund_assignment(&id),
        Err(Ok(Error::RefundUnassigned))
    );
    let deadline = b.blocked_by_normal;
    f.client().discover_group(&deadline, &1);
    let normal_key = RefundBatchKey::Normal(deadline);
    let n = finish(&f, normal_key.clone());
    assert_eq!(n.planned_count, 1);
    assert_eq!(n.required, 15_510_000);
    assert_eq!(f.client().refund_assignment(&id).batch, normal_key);
    let other = finish(&f, RefundBatchKey::Standalone(f.id(91)));
    assert_eq!(other.planned_count, 0);
    assert_eq!(f.client().refund_assignment(&id).batch, normal_key);
}
#[test]
fn normal_refund_and_payout_wait_for_the_same_fully_funded_group() {
    let (f, id, _) = normal();
    let r = f.dates().rounds.get(4).unwrap();
    f.client().discover_group(&r.contribution_deadline, &1);
    let key = RefundBatchKey::Normal(r.contribution_deadline);
    let b = finish(&f, key.clone());
    assert_eq!(b.planned_count, 1);
    f.client().top_up(&f.id(90), &b.required);
    f.client().fund_refunds(&key);
    f.time(r.payout_at);
    assert_eq!(
        f.client().try_settle_default_refund(&key, &0),
        Err(Ok(Error::GroupUnderfunded))
    );
    assert_eq!(
        f.client().try_execute_payout(&f.circle, &5),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(91), &(180 * UNIT));
    f.client().fund_group_circle(&r.contribution_deadline, &0);
    let before = f.client().accounting();
    f.client().execute_payout(&f.circle, &5);
    f.client().settle_default_refund(&key, &0);
    assert_eq!(
        f.client().accounting().controlled_cash,
        before.controlled_cash - b.required
    );
    assert_eq!(f.client().default_refund_receipt(&id).amount, b.required);
}
#[test]
fn unfinished_builder_does_not_allow_a_second_snapshot_to_skip_claims() {
    let (f, _, _) = standalone();
    f.client().discover_refund_only(&f.id(90), &1);
    assert_eq!(
        f.client().try_discover_refund_only(&f.id(91), &4),
        Err(Ok(Error::RefundDiscoveryBusy))
    );
    assert_eq!(
        f.client()
            .try_fund_refunds(&RefundBatchKey::Standalone(f.id(90))),
        Err(Ok(Error::GroupIncomplete))
    );
    finish(&f, RefundBatchKey::Standalone(f.id(90)));
    assert_eq!(
        finish(&f, RefundBatchKey::Standalone(f.id(91))).planned_count,
        0
    );
}

#[test]
fn standalone_snapshot_waits_for_all_claims_without_selective_payment() {
    let f = Fixture::new();
    let (_, early) = f.join(2, 2);
    f.join(3, 3);
    f.join(4, 4);
    let (_, late) = f.join(6, 6);
    for period in 1..=5 {
        f.client().contribute(&early, &period);
        f.client().contribute(&late, &period);
    }
    let cutoff = f.dates().rounds.get(5).unwrap().contribution_deadline + arrears::DEFAULT_SECONDS;
    f.time(f.dates().join_cutoff);
    f.client().activate_circle(&f.circle);
    f.time(cutoff + 1);
    let key = RefundBatchKey::Standalone(f.id(90));
    let b = finish(&f, key.clone());
    assert_eq!(b.planned_count, 2);
    let first = f.client().refund_assignment(&early);
    let second = f.client().refund_assignment(&late);
    assert_eq!(b.required, first.amount + second.amount);
    f.client().top_up(&f.id(91), &first.amount);
    f.client().fund_refunds(&key);
    assert_eq!(
        f.client().try_settle_default_refund(&key, &first.index),
        Err(Ok(Error::GroupUnderfunded))
    );
    assert_eq!(
        f.client().try_settle_default_refund(&key, &second.index),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(92), &second.amount);
    f.client().fund_refunds(&key);
    f.client().settle_default_refund(&key, &second.index);
    f.client().settle_default_refund(&key, &first.index);
    assert_eq!(f.client().refund_batch(&key).settled, b.required);
}
