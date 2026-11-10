use crate::{
    test::{Fixture, UNIT},
    *,
};
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    IntoVal, MuxedAddress,
};

#[path = "lifecycle_audit.rs"]
mod audit;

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
#[derive(Clone, Copy, PartialEq)]
enum AuditCase {
    Full,
    VacantFirst,
    PrePayoutDefault,
    PostPayoutDefault,
}
impl AuditCase {
    fn suffix(self) -> &'static str {
        match self {
            Self::Full => "",
            Self::VacantFirst => "-vacant-slot-1",
            Self::PrePayoutDefault => "-pre-payout-default",
            Self::PostPayoutDefault => "-post-payout-default",
        }
    }
    fn default_slot(self) -> u32 {
        match self {
            Self::PrePayoutDefault => 5,
            Self::PostPayoutDefault => 2,
            _ => 0,
        }
    }
    fn paid_periods(self) -> u32 {
        if self == Self::PrePayoutDefault {
            1
        } else {
            2
        }
    }
}
fn full_circle(duration: u32, cohort: CalendarDate, wasm: bool, payout: i128, case: AuditCase) {
    extern crate std;
    use audit::{wire, Audit};
    use serde_json::{json, Value};
    use std::string::ToString;
    let scenario = std::format!(
        "{}-{}m-{}usdc-{:04}-{:02}-{:02}{}",
        if wasm { "wasm" } else { "native" },
        duration,
        payout / UNIT,
        cohort.year,
        cohort.month,
        cohort.day,
        case.suffix()
    );
    let f = Fixture::new_config_with_payout(duration, cohort.clone(), wasm, payout);
    let mut audit = Audit::new(&f, scenario);
    let circle = f.client().circle(&f.circle);
    audit.record(&f, "fixture_bootstrap", None, json!({
        "scenario_kind": case.suffix().trim_start_matches('-'),
        "execution": if wasm { "exact_standard_release_wasm" } else { "native_rust" },
        "duration_months": duration, "payout_atomic": payout.to_string(),
        "cohort": {"year": cohort.year, "month": cohort.month, "day": cohort.day},
        "mock_usdc": true, "mock_authorization": true,
        "bootstrap_operator_mint_atomic": (1_000_000 * UNIT).to_string(),
        "token_address": wire(&f.env, f.token.clone()),
        "bootstrap_scope": "Contract registrations, circle creation and operator mock funding precede this initial snapshot.",
        "clock_scope": "Business timestamps advance; ledger sequence stays fixed, so this does not cover TTL aging or archival.",
    }), "Circle", wire(&f.env, circle), false);
    let mut members = std::collections::BTreeMap::new();
    for slot in 1..=duration {
        if case == AuditCase::VacantFirst && slot == 1 {
            continue;
        }
        let member = f.join_observed(f.circle.clone(), slot, slot as u8 + 10, |operation, actor, response_type, arguments, response| {
            if operation == "fixture_member_created" { audit.add_member(slot, actor); }
            if operation == "fixture_mint" { audit.minted_member(); }
            let fixture = operation.starts_with("fixture_");
            audit.record(&f, operation, if fixture { None } else { Some(actor) },
                json!({"slot": slot, "target": wire(&f.env, actor.clone()), "scval": wire(&f.env, arguments)}),
                response_type, wire(&f.env, response), !fixture);
        });
        members.insert(slot, member);
    }
    let top_up = f.client().top_up(&f.id(200), &(10000 * UNIT));
    audit.record(
        &f,
        "top_up",
        Some(&f.operator),
        json!({"id": wire(&f.env, f.id(200)), "amount_atomic": (10000 * UNIT).to_string()}),
        "ReserveTopUp",
        wire(&f.env, top_up),
        true,
    );
    let dates = f.dates();
    f.time(dates.join_cutoff);
    audit.record(
        &f,
        "clock_advance",
        None,
        json!({"boundary": "join_cutoff"}),
        "()",
        Value::Null,
        false,
    );
    let activation = f.client().activate_circle(&f.circle);
    audit.record(
        &f,
        "activate_circle",
        Some(&f.operator),
        json!({"circle_id": wire(&f.env, f.circle.clone())}),
        "CircleActivation",
        wire(&f.env, activation),
        true,
    );
    let default_slot = case.default_slot();
    let default_at = if default_slot > 0 {
        dates
            .rounds
            .get(case.paid_periods())
            .unwrap()
            .contribution_deadline
            + 90 * 86400
    } else {
        0
    };
    let mut default_done = false;
    let mut refunded = false;
    for round in dates.rounds.iter() {
        if default_slot > 0 && !default_done && default_at < round.contribution_deadline {
            f.time(default_at + 1);
            audit.record(
                &f,
                "clock_advance",
                None,
                json!({"boundary": "after_day_90"}),
                "()",
                Value::Null,
                false,
            );
            let id = &members[&default_slot].1;
            let record = f.client().process_default(id);
            audit.record(
                &f,
                "process_default",
                Some(&f.operator),
                json!({"slot": default_slot}),
                "DefaultRecord",
                wire(&f.env, record.clone()),
                true,
            );
            assert_eq!(record.default_at, default_at);
            assert_eq!(record.pre_payout, case == AuditCase::PrePayoutDefault);
            assert_eq!(
                record.principal,
                if record.pre_payout { 0 } else { 120 * UNIT }
            );
            let retry = f.client().process_default(id);
            audit.record(
                &f,
                "default_retry",
                Some(&f.operator),
                json!({"slot": default_slot}),
                "DefaultRecord",
                wire(&f.env, retry.clone()),
                true,
            );
            assert_eq!(retry, record);
            if case == AuditCase::PostPayoutDefault {
                let loan = f.client().process_loan(id, &24);
                audit.record(
                    &f,
                    "process_loan",
                    Some(&f.operator),
                    json!({"slot": default_slot, "limit": 24}),
                    "Loan",
                    wire(&f.env, loan.clone()),
                    true,
                );
                assert_eq!(loan.initial_principal, 120 * UNIT);
                assert_eq!(loan.interest_owed, 48_000_000);
            }
            default_done = true;
        }
        f.time(round.contribution_deadline);
        audit.record(
            &f,
            "clock_advance",
            None,
            json!({"boundary": "contribution_deadline_inclusive", "period": round.period}),
            "()",
            Value::Null,
            false,
        );
        for (&slot, (member, id)) in &members {
            if slot == default_slot && round.period > case.paid_periods() {
                continue;
            }
            let receipt = f.client().contribute(id, &round.period);
            audit.record(&f, "pay_installment", Some(member),
                json!({"slot": slot, "period": round.period, "payment_id": wire(&f.env, receipt.id.clone()), "amount_atomic": receipt.amount.to_string()}),
                "PaymentReceipt", wire(&f.env, receipt), true);
        }
        f.time(round.contribution_deadline + 1);
        audit.record(
            &f,
            "clock_advance",
            None,
            json!({"boundary": "after_contribution_deadline", "period": round.period}),
            "()",
            Value::Null,
            false,
        );
        if default_slot > 0 && round.period > case.paid_periods() && !default_done {
            let state = f.client().process_arrears(&members[&default_slot].1);
            audit.record(
                &f,
                "process_arrears",
                Some(&f.operator),
                json!({"slot": default_slot, "period": round.period}),
                "ArrearsState",
                wire(&f.env, state),
                true,
            );
        }
        let group = f.client().discover_group(&round.contribution_deadline, &1);
        audit.record(
            &f,
            "discover_group",
            Some(&f.operator),
            json!({"deadline": round.contribution_deadline, "limit": 1, "period": round.period}),
            "FundingGroup",
            wire(&f.env, group.clone()),
            true,
        );
        assert!(group.complete);
        let funded = f
            .client()
            .fund_group_circle(&round.contribution_deadline, &0);
        audit.record(
            &f,
            "fund_group_circle",
            Some(&f.operator),
            json!({"deadline": round.contribution_deadline, "index": 0, "period": round.period}),
            "FundingGroup",
            wire(&f.env, funded),
            true,
        );
        if case != AuditCase::Full {
            let funding = f.client().circle_funding(&f.circle, &round.period);
            audit.record(
                &f,
                "coverage_snapshot",
                None,
                json!({"period": round.period}),
                "CircleFunding",
                wire(&f.env, funding),
                false,
            );
        }
        let mut refunds_ready = false;
        for _ in 0..1000 {
            let batch = f
                .client()
                .discover_refunds(&round.contribution_deadline, &4);
            audit.record(&f, "discover_refunds", Some(&f.operator), json!({"deadline": round.contribution_deadline, "limit": 4, "period": round.period}), "RefundBatch", wire(&f.env, batch.clone()), true);
            if batch.stage == RefundDiscoveryStage::Complete {
                let funded = f
                    .client()
                    .fund_refunds(&RefundBatchKey::Normal(round.contribution_deadline));
                audit.record(
                    &f,
                    "fund_refunds",
                    Some(&f.operator),
                    json!({"deadline": round.contribution_deadline, "period": round.period}),
                    "RefundBatch",
                    wire(&f.env, funded),
                    true,
                );
                refunds_ready = true;
                break;
            }
        }
        assert!(refunds_ready, "refund discovery must finish");
        if case != AuditCase::Full {
            let status = f.client().funding_status(&round.contribution_deadline);
            assert!(status.fully_funded);
            audit.record(
                &f,
                "group_ready",
                None,
                json!({"period": round.period}),
                "GroupFundingStatus",
                wire(&f.env, status),
                false,
            );
        }
        f.time(round.payout_at);
        audit.record(
            &f,
            "clock_advance",
            None,
            json!({"boundary": "payout_at", "period": round.period}),
            "()",
            Value::Null,
            false,
        );
        let before = f.client().accounting().controlled_cash;
        let receipt = f.client().execute_payout(&f.circle, &round.period);
        audit.record(
            &f,
            "execute_payout",
            Some(&f.operator),
            json!({"period": round.period, "circle_id": wire(&f.env, f.circle.clone())}),
            "PayoutSettlement",
            wire(&f.env, receipt.clone()),
            true,
        );
        let pool_payout = (case == AuditCase::VacantFirst && round.period == 1)
            || (case == AuditCase::PrePayoutDefault && round.period == default_slot);
        assert_eq!(receipt.recipient.is_none(), pool_payout);
        assert_eq!(receipt.amount, payout);
        assert_eq!(receipt.scheduled_at, round.payout_at);
        assert_eq!(
            f.client().accounting().controlled_cash,
            before - if pool_payout { 0 } else { payout }
        );
        let retry = f.client().execute_payout(&f.circle, &round.period);
        audit.record(
            &f,
            "payout_retry",
            Some(&f.operator),
            json!({"period": round.period, "circle_id": wire(&f.env, f.circle.clone())}),
            "PayoutSettlement",
            wire(&f.env, retry.clone()),
            true,
        );
        assert_eq!(retry, receipt);
        if case == AuditCase::PrePayoutDefault && default_done && !refunded {
            let id = &members[&default_slot].1;
            let assignment = f.client().refund_assignment(id);
            audit.record(
                &f,
                "refund_assignment",
                None,
                json!({"slot": default_slot}),
                "RefundAssignment",
                wire(&f.env, assignment.clone()),
                false,
            );
            let refund = f
                .client()
                .settle_default_refund(&assignment.batch, &assignment.index);
            audit.record(
                &f,
                "settle_default_refund",
                Some(&f.operator),
                json!({"slot": default_slot, "index": assignment.index}),
                "DefaultRefundReceipt",
                wire(&f.env, refund.clone()),
                true,
            );
            assert_eq!(refund.amount, 91_140_000);
            let retry = f
                .client()
                .settle_default_refund(&assignment.batch, &assignment.index);
            audit.record(
                &f,
                "refund_retry",
                Some(&f.operator),
                json!({"slot": default_slot, "index": assignment.index}),
                "DefaultRefundReceipt",
                wire(&f.env, retry.clone()),
                true,
            );
            assert_eq!(retry, refund);
            refunded = true;
        }
    }
    if case == AuditCase::PostPayoutDefault {
        let (member, id) = &members[&default_slot];
        let loan = f.client().process_loan(id, &24);
        audit.record(
            &f,
            "process_loan",
            Some(&f.operator),
            json!({"slot": default_slot, "limit": 24}),
            "Loan",
            wire(&f.env, loan.clone()),
            true,
        );
        let principal = f.client().repay_loan(&f.id(220), id, &loan.principal);
        audit.record(
            &f,
            "repay_loan",
            Some(member),
            json!({"slot": default_slot, "phase": "principal"}),
            "LoanRepayment",
            wire(&f.env, principal.clone()),
            true,
        );
        assert_eq!(principal.principal, 120 * UNIT);
        assert_eq!(principal.interest, 0);
        let charges = 365_700_000i128;
        let payment = f.client().repay_loan(&f.id(221), id, &charges);
        audit.record(
            &f,
            "repay_loan",
            Some(member),
            json!({"slot": default_slot, "phase": "charges"}),
            "LoanRepayment",
            wire(&f.env, payment.clone()),
            true,
        );
        assert_eq!(payment.amount, charges);
        let retry = f.client().repay_loan(&f.id(221), id, &charges);
        audit.record(
            &f,
            "loan_repayment_retry",
            Some(member),
            json!({"slot": default_slot, "phase": "charges"}),
            "LoanRepayment",
            wire(&f.env, retry.clone()),
            true,
        );
        assert_eq!(retry, payment);
        let completion = f.client().complete_enrollment(id);
        audit.record(
            &f,
            "complete_enrollment",
            Some(member),
            json!({"slot": default_slot}),
            "Enrollment",
            wire(&f.env, completion),
            true,
        );
        let loan = f.client().loan(id);
        audit.record(
            &f,
            "loan_final",
            None,
            json!({"slot": default_slot}),
            "Loan",
            wire(&f.env, loan.clone()),
            false,
        );
        assert_eq!(loan.principal, 0);
        assert_eq!(loan.interest_owed, 0);
    }
    let a = f.client().accounting();
    let net = match case {
        AuditCase::Full => payout * if duration == 6 { 2500 } else { 3300 } / 10000,
        AuditCase::VacantFirst => 198_000_000,
        AuditCase::PrePayoutDefault => 688_860_000,
        AuditCase::PostPayoutDefault => 695_700_000,
    };
    assert_eq!(a.controlled_cash, 10000 * UNIT + net);
    assert_eq!(a.payout_cash, 0);
    assert_eq!(a.advance_receivable, 0);
    assert_eq!(a.refund_reserved_cash, 0);
    assert_eq!(f.balance(&f.vault), a.controlled_cash);
    for (&slot, (_, id)) in &members {
        let record = f.client().enrollment(id);
        let expected_complete = !(case == AuditCase::PrePayoutDefault && slot == default_slot);
        assert_eq!(record.completed, expected_complete);
        let p = f.client().member_profile(&record.request.member);
        assert_eq!(
            p.completed_circles,
            if slot == 1 {
                3
            } else if expected_complete {
                1
            } else {
                0
            }
        );
        assert_eq!(p.months.len(), duration);
        audit.record(
            &f,
            if expected_complete {
                "member_completed"
            } else {
                "member_defaulted"
            },
            None,
            json!({"slot": slot, "profile": wire(&f.env, p)}),
            "Enrollment",
            wire(&f.env, record),
            false,
        );
    }
    if case != AuditCase::Full {
        for (&slot, (_, id)) in &members {
            for period in 1..=duration {
                let obligation = f.client().obligation(id, &period);
                audit.record(
                    &f,
                    "obligation_final",
                    None,
                    json!({"slot": slot, "period": period}),
                    "Obligation",
                    wire(&f.env, obligation),
                    false,
                );
            }
        }
        if default_slot > 0 {
            let state = f.client().arrears(&members[&default_slot].1);
            audit.record(
                &f,
                "arrears_final",
                None,
                json!({"slot": default_slot}),
                "ArrearsState",
                wire(&f.env, state),
                false,
            );
        }
        let state = f.client().circle_enrollment(&f.circle);
        let defaults = f.client().default_count();
        let loans = rosca_loans::LoanManagerClient::new(&f.env, &f.loans).count();
        audit.record(
            &f,
            "circle_final",
            None,
            json!({"default_count": defaults, "loan_count": loans}),
            "CircleEnrollment",
            wire(&f.env, state),
            false,
        );
        assert_eq!(defaults, if default_slot > 0 { 1 } else { 0 });
        assert_eq!(
            loans,
            if case == AuditCase::PostPayoutDefault {
                1
            } else {
                0
            }
        );
    }
    audit.finish(&f, json!({"duration_months": duration, "payout_atomic": payout.to_string(), "rounds_settled": duration, "expected_pool_change_atomic": net.to_string(), "expected_reserve_atomic": (10000 * UNIT + net).to_string(), "terminal_condition": "All rounds settled; participating members complete except pre-payout replaced member; no payout/refund/advance liability; post-payout loan repaid. Pool cash retained. No separate close_circle entrypoint."}));
}

fn full_matrix(wasm: bool) {
    extern crate std;
    let wasm = wasm || std::env::var_os("ROSCA_TEST_RELEASE_WASM").is_some();
    let filter = std::env::var("ROSCA_LOCAL_AUDIT_SCENARIO").ok();
    let suite = std::env::var("ROSCA_LOCAL_AUDIT_SUITE").unwrap_or_else(|_| "all".into());
    assert!(["all", "on-time", "adverse"].contains(&suite.as_str()));
    let mut executed = 0;
    for duration in [6, 10, 12] {
        for day in [1, 15] {
            for dollars in [180, 240, 300] {
                if suite == "adverse" {
                    continue;
                }
                let name = std::format!(
                    "{}-{}m-{}usdc-2028-02-{:02}",
                    if wasm { "wasm" } else { "native" },
                    duration,
                    dollars,
                    day
                );
                if filter.as_ref().is_some_and(|selected| selected != &name) {
                    continue;
                }
                full_circle(
                    duration,
                    CalendarDate {
                        year: 2028,
                        month: 2,
                        day,
                    },
                    wasm,
                    dollars * UNIT,
                    AuditCase::Full,
                );
                executed += 1;
            }
        }
    }
    for case in [
        AuditCase::VacantFirst,
        AuditCase::PrePayoutDefault,
        AuditCase::PostPayoutDefault,
    ] {
        if suite == "on-time" {
            continue;
        }
        let name = std::format!(
            "{}-6m-180usdc-2028-02-01{}",
            if wasm { "wasm" } else { "native" },
            case.suffix()
        );
        if filter.as_ref().is_some_and(|selected| selected != &name) {
            continue;
        }
        full_circle(
            6,
            CalendarDate {
                year: 2028,
                month: 2,
                day: 1,
            },
            wasm,
            180 * UNIT,
            case,
        );
        executed += 1;
    }
    assert!(executed > 0, "scenario filter matched no lifecycle case");
}
#[test]
fn native_all_durations_both_cohorts_and_february() {
    full_matrix(false);
}
#[test]
#[ignore = "run after scripts/build.sh; exercises exact release WASMs"]
fn wasm_all_durations_both_cohorts_and_february() {
    full_matrix(true);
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
