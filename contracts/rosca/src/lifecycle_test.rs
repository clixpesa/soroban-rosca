use crate::{
    test::{Fixture, UNIT},
    *,
};
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal, MuxedAddress,
};

#[test]
fn exact_operator_authorization_includes_nested_token_transfer() {
    let f = Fixture::new();
    let before = f.client().accounting();
    let id = f.id(210);
    let transfer = MockAuthInvoke {
        contract: &f.token,
        fn_name: "transfer",
        args: (
            f.operator.clone(),
            MuxedAddress::from(f.vault.clone()),
            17i128,
        )
            .into_val(&f.env),
        sub_invokes: &[],
    };
    let children = [transfer];
    let args: soroban_sdk::Vec<soroban_sdk::Val> = (id.clone(), 17i128).into_val(&f.env);
    let incomplete = MockAuthInvoke {
        contract: &f.contract,
        fn_name: "top_up",
        args: args.clone(),
        sub_invokes: &[],
    };
    f.env.mock_auths(&[MockAuth {
        address: &f.operator,
        invoke: &incomplete,
    }]);
    assert!(f.client().try_top_up(&id, &17).is_err());
    assert_eq!(f.client().accounting(), before);
    let complete = MockAuthInvoke {
        contract: &f.contract,
        fn_name: "top_up",
        args,
        sub_invokes: &children,
    };
    f.env.mock_auths(&[MockAuth {
        address: &f.operator,
        invoke: &complete,
    }]);
    assert_eq!(f.client().top_up(&id, &17).amount, 17);
    assert_eq!(f.balance(&f.vault), 17);
}

#[test]
fn failed_token_transfer_rolls_back_both_contracts_and_retry_receipt() {
    let f = Fixture::new();
    let before = f.client().accounting();
    let payer = f.balance(&f.operator);
    let id = f.id(211);
    crate::test::TestTokenClient::new(&f.env, &f.token).fail_after_debit(&true);
    assert!(f.client().try_top_up(&id, &17).is_err());
    assert_eq!(f.client().accounting(), before);
    assert_eq!(f.balance(&f.operator), payer);
    assert_eq!(f.balance(&f.vault), 0);
    assert!(f.client().try_top_up_receipt(&id).is_err());
    crate::test::TestTokenClient::new(&f.env, &f.token).fail_after_debit(&false);
    assert_eq!(f.client().top_up(&id, &17).amount, 17);
    assert_eq!(f.client().top_up(&id, &17).amount, 17);
    assert_eq!(f.balance(&f.vault), 17);
}
fn full_circle(duration: u32, cohort: CalendarDate, wasm: bool) {
    let f = Fixture::new_config(duration, cohort, wasm);
    for slot in 1..=duration {
        f.join(slot, slot as u8 + 10);
    }
    f.client().top_up(&f.id(200), &(10000 * UNIT));
    let dates = f.dates();
    f.time(dates.join_cutoff);
    f.client().activate_circle(&f.circle);
    for round in dates.rounds.iter() {
        f.time(round.contribution_deadline);
        for slot in 1..=duration {
            f.client().contribute(&f.id(slot as u8 + 10), &round.period);
        }
        f.time(round.contribution_deadline + 1);
        let group = f.client().discover_group(&round.contribution_deadline, &1);
        assert!(group.complete);
        f.client()
            .fund_group_circle(&round.contribution_deadline, &0);
        f.ready_refunds(round.contribution_deadline);
        f.time(round.payout_at);
        let before = f.client().accounting().controlled_cash;
        let receipt = f.client().execute_payout(&f.circle, &round.period);
        assert!(receipt.recipient.is_some());
        assert_eq!(receipt.amount, 180 * UNIT);
        assert_eq!(receipt.scheduled_at, round.payout_at);
        assert_eq!(f.client().accounting().controlled_cash, before - 180 * UNIT);
        assert_eq!(f.client().execute_payout(&f.circle, &round.period), receipt);
    }
    let a = f.client().accounting();
    let net = if duration == 6 {
        45 * UNIT
    } else {
        594_000_000
    };
    assert_eq!(a.controlled_cash, 10000 * UNIT + net);
    assert_eq!(a.payout_cash, 0);
    assert_eq!(a.advance_receivable, 0);
    assert_eq!(a.refund_reserved_cash, 0);
    assert_eq!(f.balance(&f.vault), a.controlled_cash);
    for slot in 1..=duration {
        let record = f.client().enrollment(&f.id(slot as u8 + 10));
        assert!(record.completed);
        let p = f.client().member_profile(&record.request.member);
        assert_eq!(p.completed_circles, if slot == 1 { 3 } else { 1 });
        assert_eq!(p.months.len(), duration);
    }
}
#[test]
fn native_all_durations_both_cohorts_and_february() {
    for duration in [6, 10, 12] {
        for day in [1, 15] {
            full_circle(
                duration,
                CalendarDate {
                    year: 2028,
                    month: 2,
                    day,
                },
                false,
            );
        }
    }
}
#[test]
#[ignore = "run after scripts/build.sh; exercises exact release WASMs"]
fn wasm_all_durations_both_cohorts_and_february() {
    for duration in [6, 10, 12] {
        for day in [1, 15] {
            full_circle(
                duration,
                CalendarDate {
                    year: 2028,
                    month: 2,
                    day,
                },
                true,
            );
        }
    }
}
#[test]
fn twelve_member_twelve_period_partial_escrow_activation() {
    let f = Fixture::new_config(
        12,
        CalendarDate {
            year: 2028,
            month: 2,
            day: 1,
        },
        false,
    );
    for slot in 1..=12 {
        let (_, id) = f.join(slot, slot as u8 + 10);
        for period in 1..=12 {
            let request = f.id((slot * 12 + period + 30) as u8);
            f.client().pay_installment(&request, &id, &period, &1);
        }
    }
    let before = f.client().accounting();
    assert_eq!(before.refund_reserved_cash, 144);
    f.time(f.dates().join_cutoff);
    let activation = f.client().activate_circle(&f.circle);
    let resources = f.env.cost_estimate().resources();
    extern crate std;
    std::println!("12-member activation resources: {resources:?}");
    assert!(resources.instructions <= 400_000_000);
    assert!(resources.mem_bytes <= 41_943_040);
    assert!(resources.write_entries <= 200);
    assert!(resources.memory_read_entries <= 400);
    assert!(resources.contract_events_size_bytes <= 16_384);
    assert_eq!(activation.released_member_cash, 144);
    let after = f.client().accounting();
    assert_eq!(after.controlled_cash, before.controlled_cash);
    assert_eq!(after.refund_reserved_cash, 0);
    assert_eq!(after.payout_cash + after.pool_cash, 144);
}
#[test]
fn two_viable_circles_share_one_full_funding_guard() {
    let f = Fixture::new();
    f.viable();
    let second = f.id(90);
    let request = f.client().circle(&f.circle).request;
    f.client().create_circle(&second, &request);
    for slot in 2..=5 {
        f.join_circle(second.clone(), slot, slot as u8 + 20);
    }
    let r = f.dates().rounds.get(0).unwrap();
    f.time(r.contribution_deadline + 1);
    assert!(
        !f.client()
            .discover_group(&r.contribution_deadline, &1)
            .complete
    );
    let g = f.client().discover_group(&r.contribution_deadline, &1);
    assert_eq!(g.required, 360 * UNIT);
    f.client().top_up(&f.id(91), &(180 * UNIT));
    f.client().fund_group_circle(&r.contribution_deadline, &0);
    f.ready_refunds(r.contribution_deadline);
    f.time(r.payout_at);
    assert_eq!(
        f.client().try_execute_payout(&f.circle, &1),
        Err(Ok(Error::GroupUnderfunded))
    );
    f.client().top_up(&f.id(92), &(180 * UNIT));
    f.client().fund_group_circle(&r.contribution_deadline, &1);
    f.client().execute_payout(&f.circle, &1);
    f.client().execute_payout(&second, &1);
    assert_eq!(
        f.client().funding_group(&r.contribution_deadline).settled,
        360 * UNIT
    );
}
#[test]
fn reserve_rejects_direct_noncore_financial_instructions() {
    let f = Fixture::new();
    let before = rosca_reserve::ReserveContractClient::new(&f.env, &f.vault).accounting();
    f.env.set_auths(&[]);
    let vault = rosca_reserve::ReserveContractClient::new(&f.env, &f.vault);
    assert!(vault.try_commit(&before).is_err());
    assert!(vault
        .try_receive(&f.operator, &1, &before, &before)
        .is_err());
    assert!(vault
        .try_send(&f.operator, &1, &false, &before, &before)
        .is_err());
    assert_eq!(vault.accounting(), before);
}
