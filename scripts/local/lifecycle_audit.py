#!/usr/bin/env python3
"""Run and independently reconcile local full-lifecycle audit traces.

Python standard library only. Uses mock USDC and mocked authorization in an
isolated SDK test environment; never reads keys or broadcasts transactions.
"""
from __future__ import annotations

import argparse
import csv
import datetime as dt
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import uuid
import zipfile

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("rosca_ops", ROOT / "scripts/ops/rosca_ops.py")
ops = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ops)
SCALE = 10_000_000
RATES = {
    6: [1400, 1000, 700, 0, -200, -400],
    10: [1500, 1200, 900, 600, 300, 0, 0, -200, -400, -600],
    12: [1600, 1400, 1100, 700, 400, 100, 0, 0, -200, -400, -600, -800],
}
ADVERSE_CASES = ("vacant-slot-1", "pre-payout-default", "post-payout-default")
TESTS = {
    "native": "lifecycle_test::native_all_durations_both_cohorts_and_february",
    "wasm": "lifecycle_test::wasm_all_durations_both_cohorts_and_february",
}


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


def money(amount):
    amount = int(amount)
    sign = "-" if amount < 0 else ""
    whole, fraction = divmod(abs(amount), SCALE)
    return f"{sign}{whole}.{fraction:07d}"


def utc(timestamp):
    return dt.datetime.fromtimestamp(int(timestamp), dt.timezone.utc).isoformat()


def native(value):
    if value == "void":
        return None
    if isinstance(value, list):
        return [native(item) for item in value]
    if isinstance(value, dict):
        if len(value) == 1:
            key, part = next(iter(value.items()))
            if key == "vec":
                return [native(item) for item in part]
            if key == "map":
                return {str(native(item["key"])): native(item["val"]) for item in part}
            if key in ("u32", "i32", "u64", "i64", "timepoint", "duration"):
                return int(part)
            if key in ("bool", "u32", "i32", "u64", "i64", "i128", "u128", "address", "symbol", "bytes", "string"):
                return part
        return {key: native(part) for key, part in value.items()}
    return value


def require(condition, message):
    if not condition:
        raise ValueError(message)


def reconcile_rows(rows, schemas):
    require(rows and rows[0]['operation'] == 'fixture_bootstrap', 'missing bootstrap')
    require(rows[-1]['operation'] == 'scenario_completed', 'incomplete scenario')
    setup = rows[0]['arguments']
    duration, payout = setup['duration_months'], int(setup['payout_atomic'])
    kind = setup.get('scenario_kind', '')
    require(kind in ('', *ADVERSE_CASES), 'unknown scenario kind')
    require(duration in RATES and payout in (180 * SCALE, 240 * SCALE, 300 * SCALE), 'unexpected economics')
    if kind:
        require(duration == 6 and payout == 180 * SCALE and setup['cohort'] == {'year': 2028, 'month': 2, 'day': 1}, 'unexpected adverse scenario configuration')
    default_slot = {'pre-payout-default': 5, 'post-payout-default': 2}.get(kind, 0)
    paid_periods = 1 if kind == 'pre-payout-default' else 2
    slots = set(range(1, duration + 1)) - ({1} if kind == 'vacant-slot-1' else set())
    expected_payments = {(slot, period) for slot in slots for period in range(1, duration + 1) if slot != default_slot or period <= paid_periods}
    circle = ops.decode_record('Circle', native(rows[0]['response']), schemas)
    calendar = circle['calendar']
    expected_calendar = ops.circle_calendar(dt.date(**setup['cohort']), duration)
    require(all(calendar[key] == expected_calendar[key] for key in ('cohort', 'opens_at', 'starts_at', 'join_cutoff', 'rounds')), 'calendar mismatch')
    require(setup['mock_usdc'] and setup['mock_authorization'], 'scope must disclose mocks')
    labels = {balance['label']: balance['address'] for balance in rows[0]['balances']}
    require(len(set(labels.values())) == len(labels), 'duplicate role/contract identity')

    def terms(slot):
        adjustment = payout * RATES[duration][slot - 1] // 10_000
        fee, reward = max(adjustment, 0), max(-adjustment, 0)
        return (payout - reward) // duration, fee // duration, reward // duration

    default_at = calendar['rounds'][paid_periods]['contribution_deadline'] + 90 * 86400 if default_slot else 0
    if default_slot:
        principal_part, fee_part, _ = terms(default_slot)
        installment = principal_part + fee_part
        penalties = (installment * 3 + installment * 2 * 3) // 100
        daily_fees = installment * 2 * 30 // 100
        retained_fees = sum(fee_part for period in range(paid_periods + 1, duration + 1) if calendar['rounds'][period - 1]['contribution_deadline'] <= default_at)
        waived_fees = (duration - paid_periods) * fee_part - retained_fees
        principal_debt = 0 if kind == 'pre-payout-default' else principal_part * (duration - paid_periods)
        refund_due = max(0, installment * paid_periods - retained_fees - penalties - daily_fees) if kind == 'pre-payout-default' else 0
    else:
        principal_debt = refund_due = penalties = daily_fees = retained_fees = waived_fees = 0
    suffix = '-' + kind if kind else ''
    mode = 'wasm' if setup['execution'] == 'exact_standard_release_wasm' else 'native'
    cohort = dt.date(**setup['cohort']).isoformat()
    require(rows[0]['scenario_id'] == f'{mode}-{duration}m-{payout // SCALE}usdc-{cohort}{suffix}', 'scenario identity mismatch')
    previous, previous_ledger = {}, None
    members, payments, payouts, retries, completions = {}, {}, {}, {}, {}
    defaults, default_retries, refunds, refund_retries, repayments, repayment_retries = [], [], [], [], [], []
    coverage, ready_groups, final_obligations = {}, {}, {}
    final_loan = final_arrears = final_circle = None
    final_circle_arguments = None
    activation = assignment = None
    outputs, last_timestamp = [], -1
    cash_in = cash_out = top_ups = 0
    auth_functions = {
        'submit_assessment': 'submit_assessment', 'join': 'join', 'top_up': 'top_up',
        'pay_installment': 'pay_installment', 'activate_circle': 'activate_circle',
        'discover_group': 'discover_group', 'fund_group_circle': 'fund_group_circle',
        'discover_refunds': 'discover_refunds', 'fund_refunds': 'fund_refunds',
        'execute_payout': 'execute_payout', 'payout_retry': 'execute_payout',
        'process_arrears': 'process_arrears', 'process_default': 'process_default',
        'default_retry': 'process_default', 'process_loan': 'process_loan',
        'repay_loan': 'repay_loan', 'loan_repayment_retry': 'repay_loan',
        'settle_default_refund': 'settle_default_refund', 'refund_retry': 'settle_default_refund',
        'complete_enrollment': 'complete_enrollment',
    }
    for index, row in enumerate(rows):
        require(row['sequence'] == index and row['scenario_id'] == rows[0]['scenario_id'], 'broken sequence')
        timestamp = int(row['simulated_timestamp'])
        require(timestamp >= last_timestamp, 'time moved backward')
        last_timestamp = timestamp
        balances = {item['address']: int(item['amount_atomic']) for item in row['balances']}
        require(len(balances) == len(row['balances']) and min(balances.values()) >= 0, 'invalid balance inventory')
        require(sum(balances.values()) == int(row['mock_supply_atomic']), 'mock supply mismatch')
        custody = ops.decode_record('CustodyStatus', native(row['custody']), schemas)
        ledger = {key: int(value) for key, value in custody['accounting'].items()}
        require(min(ledger.values()) >= 0, 'negative ledger bucket')
        require(sum(ledger[key] for key in ('pool_cash', 'payout_cash', 'refund_reserved_cash', 'reward_reserved_cash')) == ledger['controlled_cash'], 'ledger does not reconcile')
        require(int(custody['actual_token_balance']) == ledger['controlled_cash'] == balances[labels['reserve']], 'custody is not backed')
        require(int(custody['backing_shortfall']) == int(custody['unallocated_cash']) == 0, 'unbacked or unallocated cash')
        require(balances[labels['core']] == balances[labels['loans']] == 0, 'cash escaped reserve custody')
        operation = row['operation']
        response = ops.decode_record(row['response_type'], native(row['response']), schemas)
        arguments = native(row['arguments'])
        changes = {address: amount - previous.get(address, 0) for address, amount in balances.items() if amount != previous.get(address, 0)} if index else {}
        moves = []
        if operation == 'fixture_mint':
            recipient = arguments['target']
            require(changes == {recipient: 1_000_000 * SCALE}, 'incorrect fixture mint')
            moves = [{'from': 'fixture_mint', 'to': recipient, 'amount_atomic': str(1_000_000 * SCALE)}]
        elif operation == 'execute_payout' and response['recipient'] is None:
            require(not changes, 'pool recovery transferred external cash')
            amount = int(response['amount'])
            require(previous_ledger is not None and ledger['pool_cash'] == previous_ledger['pool_cash'] + amount and ledger['payout_cash'] == previous_ledger['payout_cash'] - amount, 'pool recovery bucket mismatch')
        elif operation in ('top_up', 'pay_installment', 'execute_payout', 'repay_loan', 'settle_default_refund'):
            amount = int(response['amount'])
            if operation in ('execute_payout', 'settle_default_refund'):
                sender, recipient = labels['reserve'], response.get('recipient', response.get('member'))
                cash_out += amount
            else:
                sender, recipient = row['actor'], labels['reserve']
                cash_in += amount
            require(changes == {sender: -amount, recipient: amount}, 'transfer delta does not match receipt')
            moves = [{'from': sender, 'to': recipient, 'amount_atomic': str(amount)}]
        else:
            require(not changes, 'unexpected token movement')
        if operation in auth_functions:
            expected_actor = labels['assessor'] if operation == 'submit_assessment' else labels['administrator_operator']
            if operation in ('join', 'pay_installment', 'repay_loan', 'loan_repayment_retry', 'complete_enrollment'):
                expected_actor = response['request']['member'] if operation in ('join', 'complete_enrollment') else members[arguments['slot']]['request']['member']
            require(row['actor'] == expected_actor, 'incorrect action actor')
            require(any(auth['address'] == expected_actor and auth['invocation']['function'].get('contract') == labels['core'] and auth['invocation']['function'].get('function') == auth_functions[operation] for auth in row['mock_authorizations']), 'required actor/function absent from observed mocked auths')
        if operation == 'top_up':
            require(int(response['amount']) == 10_000 * SCALE and top_ups == 0, 'unexpected reserve top-up')
            top_ups += 1
        if operation == 'join':
            slot = int(response['request']['slot'])
            require(slot in slots and slot not in members, 'unexpected or duplicate slot')
            members[slot] = response
        elif operation == 'activate_circle':
            activation = response
            require(set(response['actual_members']) == {str(s) for s in slots}, 'activation changed actual roster')
            require(set(response['pool_positions']) == ({'1'} if kind == 'vacant-slot-1' else set()), 'incorrect vacancy ownership')
            if kind == 'vacant-slot-1':
                position = response['pool_positions']['1']
                require(int(position['payout_amount']) == payout and position['payout_period'] == 1 and {int(k): int(v) for k, v in position['scheduled_funding'].items()} == {p: payout // duration for p in range(1, duration + 1)}, 'vacancy economics changed')
        elif operation == 'pay_installment':
            slot, period = arguments['slot'], int(response['period'])
            require((slot, period) in expected_payments and (slot, period) not in payments, 'unexpected or duplicate installment')
            principal, fee, _ = terms(slot)
            require(int(response['amount']) == principal + fee, 'installment differs from independent rate schedule')
            require(int(response['principal']) == principal and int(response['service_fee']) == fee, 'component allocation mismatch')
            require(response['enrollment_id'] == members[slot]['id'], 'wrong enrollment')
            require(timestamp == calendar['rounds'][period - 1]['contribution_deadline'], 'payment did not exercise deadline equality')
            payments[slot, period] = response
        elif operation == 'coverage_snapshot':
            period = arguments['period']
            expected_advance = terms(default_slot)[0] if default_slot and period > paid_periods else 0
            expected_subsidies = sum(terms(s)[2] for s in slots)
            expected_vacancy = payout // duration if kind == 'vacant-slot-1' else 0
            require(period not in coverage and response['funded'] and not response['cancelled'], 'missing or duplicate funded coverage')
            require([int(response[k]) for k in ('advances', 'subsidies', 'vacancies')] == [expected_advance, expected_subsidies, expected_vacancy], 'coverage components mismatch')
            coverage[period] = response
        elif operation == 'group_ready':
            period = arguments['period']
            require(period not in ready_groups and response['fully_funded'] and response['snapshot_complete'] and int(response['shortfall']) == 0, 'group not fully funded')
            ready_groups[period] = response
        elif operation == 'process_arrears':
            episode = response['episodes'][0]
            misses = arguments['period'] - paid_periods
            require(episode['first_missed_at'] == default_at - 90 * 86400 and episode['default_at'] == default_at, 'arrears clock shifted')
            require(episode['penalty_assessments'] == min(misses, 2) and episode['suspended'] == (misses >= 2), 'penalty/suspension mismatch')
            require(episode['daily_days'] <= 30, 'daily fee cap exceeded')
        elif operation == 'process_default':
            require(default_slot and not defaults and arguments['slot'] == default_slot, 'unexpected formal default')
            require(response['enrollment_id'] == members[default_slot]['id'] and response['default_at'] == default_at and response['processed_at'] == timestamp == default_at + 1, 'default identity/time mismatch')
            require(response['pre_payout'] == (kind == 'pre-payout-default'), 'wrong default classification')
            remaining = terms(default_slot)[0] * (duration - paid_periods)
            expected = {'principal': principal_debt, 'replaced_principal': remaining if not principal_debt else 0, 'actual_cash_credit': sum(int(p['amount']) for (s, _), p in payments.items() if s == default_slot), 'refund_amount': refund_due, 'waived_service_fees': waived_fees, 'retained_service_fees': retained_fees if principal_debt else 0, 'retained_penalties': penalties if principal_debt else 0, 'retained_daily_fees': daily_fees if principal_debt else 0, 'service_fee_offsets': retained_fees if not principal_debt else 0, 'penalty_offsets': penalties if not principal_debt else 0, 'daily_fee_offsets': daily_fees if not principal_debt else 0}
            require(all(int(response[key]) == value for key, value in expected.items()), 'default monetary snapshot mismatch')
            defaults.append(response)
        elif operation == 'default_retry':
            require(defaults and not default_retries and response == defaults[0], 'default retry changed snapshot')
            default_retries.append(response)
        elif operation == 'process_loan':
            require(kind == 'post-payout-default' and int(response['initial_principal']) == int(response['principal']) == principal_debt, 'loan duplicates principal or early repayment')
            require(response['default_at'] == default_at and int(response['interest_owed']) == principal_debt * 4 // 100 and response['periods'] == 1, 'incorrect started-period interest')
        elif operation == 'repay_loan':
            require(kind == 'post-payout-default' and response['enrollment_id'] == members[default_slot]['id'] and len(repayments) < 2, 'unexpected loan payment')
            require(len(payouts) == duration and timestamp == calendar['rounds'][-1]['payout_at'], 'loan repayment before circle payouts completed')
            expected_parts = [principal_debt, 0, 0, 0, 0] if not repayments else [0, retained_fees, penalties, daily_fees, principal_debt * 4 // 100]
            require([int(response[k]) for k in ('principal', 'service_fees', 'penalties', 'daily_fees', 'interest')] == expected_parts and int(response['amount']) == sum(expected_parts), 'repayment allocation mismatch')
            repayments.append(response)
        elif operation == 'loan_repayment_retry':
            require(len(repayments) == 2 and not repayment_retries and response == repayments[-1], 'loan retry changed receipt')
            repayment_retries.append(response)
        elif operation == 'loan_final':
            final_loan = response
            require(int(response['principal']) == int(response['interest_owed']) == 0 and int(response['principal_paid']) == principal_debt, 'loan not fully cleared')
        elif operation == 'refund_assignment':
            require(kind == 'pre-payout-default' and assignment is None and int(response['amount']) == refund_due and response['enrollment_id'] == members[default_slot]['id'] and response['default_at'] == default_at, 'incorrect refund assignment')
            assignment = response
        elif operation == 'settle_default_refund':
            require(assignment and not refunds and int(response['amount']) == refund_due and response['batch'] == assignment['batch'] and response['enrollment_id'] == assignment['enrollment_id'] and response['member'] == members[default_slot]['request']['member'] and response['default_at'] == default_at and response['settled_at'] == timestamp, 'incorrect refund settlement')
            refunds.append(response)
        elif operation == 'refund_retry':
            require(refunds and not refund_retries and response == refunds[0], 'refund retry changed receipt')
            refund_retries.append(response)
        elif operation == 'execute_payout':
            period = int(response['period'])
            require(period not in payouts and int(response['amount']) == payout, 'duplicate/wrong payout')
            pool_owned = (kind == 'vacant-slot-1' and period == 1) or (kind == 'pre-payout-default' and period == default_slot)
            require(response['recipient'] == (None if pool_owned else members[period]['request']['member']), 'wrong recipient')
            require(timestamp == int(response['scheduled_at']) == int(response['executed_at']) == calendar['rounds'][period - 1]['payout_at'], 'payout date shifted')
            if kind:
                require(period in coverage and period in ready_groups, 'payout preceded complete funding snapshot')
            payouts[period] = response
        elif operation == 'payout_retry':
            period = int(response['period'])
            require(period not in retries and response == payouts[period], 'retry changed receipt or paid twice')
            retries[period] = response
        elif operation in ('member_completed', 'member_defaulted'):
            slot = arguments['slot']
            arguments['profile'] = ops.decode_record('MemberProfile', arguments['profile'], schemas)
            expected_complete = not (kind == 'pre-payout-default' and slot == default_slot)
            require(slot not in completions and response['completed'] == expected_complete and len(arguments['profile']['months']) == duration, 'completion or retained capacity failed')
            require(int(arguments['profile']['completed_circles']) == (3 if slot == 1 else int(expected_complete)), 'completion count mismatch')
            completions[slot] = response
        elif operation == 'obligation_final':
            key = arguments['slot'], arguments['period']
            require(key not in final_obligations and response['enrollment_id'] == members[key[0]]['id'], 'duplicate/wrong obligation')
            require(int(response['principal_due']) == int(response['principal_paid']) + int(response['principal_replaced']), 'unresolved original principal')
            require(int(response['service_fee_due']) == sum(int(response[k]) for k in ('service_fee_paid', 'fee_waived', 'fee_offset')), 'unresolved original service fee')
            require(int(response['fee_recorded']) == 0, 'unpaid fee receivable left')
            principal, fee, reward = terms(key[0])
            require([int(response[k]) for k in ('principal_due', 'service_fee_due', 'promised_discount', 'discount_funded')] == [principal, fee, reward, reward], 'original obligation schedule changed')
            missing = key[0] == default_slot and key[1] > paid_periods
            require(int(response['principal_covered']) == (principal if missing else 0), 'incorrect principal coverage')
            require(int(response['principal_replaced']) == (principal if missing and kind == 'pre-payout-default' else 0), 'incorrect replacement principal')
            require(int(response['principal_recovered']) == (principal if missing and kind == 'post-payout-default' else 0), 'incorrect advance recovery')
            final_obligations[key] = response
        elif operation == 'arrears_final':
            final_arrears = response
            episode = response['episodes'][0]
            require(response['default_finalized'] and episode['penalty_assessments'] == 2 and episode['daily_days'] == 30, 'default episode assessment/cap mismatch')
            require(all(int(charge['amount']) == int(charge['paid']) + int(charge['offset']) for charge in response['charges']), 'unsettled default charges')
        elif operation == 'circle_final':
            final_circle, final_circle_arguments = response, arguments
            require(not response['cancelled'] and set(response['slots']) == {str(s) for s in slots}, 'circle roster changed or cancelled')
            require(arguments['default_count'] == int(bool(default_slot)) and arguments['loan_count'] == int(kind == 'post-payout-default'), 'incorrect default/loan record count')
        if operation.startswith('fixture_') or operation in ('clock_advance', 'member_completed', 'member_defaulted', 'scenario_completed', 'coverage_snapshot', 'group_ready', 'refund_assignment', 'loan_final', 'obligation_final', 'arrears_final', 'circle_final'):
            require(not row['events'] and not row['mock_authorizations'], 'local step reused invocation evidence')
        decoded = {'arguments': arguments, 'response': response, 'custody': custody, 'events': native(row['events']), 'mock_authorizations': native(row['mock_authorizations'])}
        outputs.append({'raw': row, 'decoded': decoded, 'observed_transfers': moves})
        previous, previous_ledger = balances, ledger
    require(top_ups == 1, 'missing reserve top-up')
    require(set(members) == set(completions) == slots and len(payouts) == len(retries) == duration and activation is not None, 'missing joins/completions/payouts/retries')
    require(set(payments) == expected_payments, 'missing installments')
    require(len(defaults) == len(default_retries) == int(bool(default_slot)), 'missing default/retry')
    require(len(refunds) == len(refund_retries) == int(kind == 'pre-payout-default'), 'missing refund/retry')
    require(len(repayments) == 2 * int(kind == 'post-payout-default') and len(repayment_retries) == int(kind == 'post-payout-default'), 'missing loan payments/retry')
    if kind:
        require(len(coverage) == len(ready_groups) == duration and final_circle is not None and set(final_obligations) == {(s, p) for s in slots for p in range(1, duration + 1)}, 'incomplete final state/coverage')
        require((final_arrears is not None) == bool(default_slot) and (final_loan is not None) == (kind == 'post-payout-default'), 'missing terminal debt state')
    fees = sum(int(payment['service_fee']) for payment in payments.values()) + sum(int(payment['service_fees']) for payment in repayments)
    rewards = sum(terms(s)[2] * duration for s in slots)
    require(ledger['controlled_cash'] == ledger['pool_cash'] == cash_in - cash_out, 'terminal pool mismatch')
    require(ledger['fees_collected'] == fees and ledger['rewards_funded'] == rewards, 'fee/reward counters mismatch')
    require(all(ledger[key] == 0 for key in ('payout_cash', 'refund_reserved_cash', 'reward_reserved_cash', 'advance_receivable', 'unpaid_fee_receivable')), 'remaining terminal liability')
    require(sum(int(o['principal_covered']) for o in final_obligations.values()) == sum(int(c['advances']) for c in coverage.values()), 'coverage does not reconcile with obligations')
    if kind == 'post-payout-default':
        require(sum(int(o['principal_recovered']) for o in final_obligations.values()) == principal_debt, 'coverage recovered incorrectly')
    participants = []
    for slot, enrollment in sorted(members.items()):
        address = enrollment['request']['member']
        installments_paid = sum(int(p['amount']) for (s, _), p in payments.items() if s == slot)
        debt_paid = sum(int(p['amount']) for p in repayments) if slot == default_slot else 0
        paid = installments_paid + debt_paid
        received_payout = payout if payouts[slot]['recipient'] == address else 0
        received_refund = refund_due if slot == default_slot else 0
        require(previous[address] == 1_000_000 * SCALE - paid + received_payout + received_refund, 'member final balance mismatch')
        principal, fee, reward = terms(slot)
        participant = {'slot': slot, 'address': address, 'enrollment_id': enrollment['id'], 'initial_mock_usdc': money(1_000_000 * SCALE), 'per_installment_usdc': money(principal + fee), 'service_fee_usdc': money(fee * duration), 'discount_usdc': money(reward * duration), 'total_paid_usdc': money(paid), 'payout_usdc': money(received_payout), 'final_mock_usdc': money(previous[address]), 'completed': completions[slot]['completed']}
        if kind:
            participant.update(installments_paid_usdc=money(installments_paid), loan_repaid_usdc=money(debt_paid), default_refund_usdc=money(received_refund), defaulted=slot == default_slot)
        participants.append(participant)
    summary = {'scenario_id': rows[0]['scenario_id'], 'duration_months': duration, 'payout_usdc': money(payout), 'cohort': setup['cohort'], 'operations': len(rows), 'payments': len(payments), 'payouts': len(payouts), 'payout_retries': len(retries), 'member_paid_atomic': str(sum(int(p['amount']) for p in payments.values()) + sum(int(p['amount']) for p in repayments)), 'fees_collected_atomic': str(fees), 'rewards_funded_atomic': str(rewards), 'final_reserve_atomic': str(ledger['controlled_cash']), 'participants': participants, 'roles_and_contracts': {**labels, 'mock_usdc': native(setup['token_address'])}, 'passed': True}
    if kind:
        summary.update(scenario_kind=kind, default_record=defaults[0] if defaults else None, pool_payout_recoveries=sum(p['recipient'] is None for p in payouts.values()), external_member_payouts=sum(p['recipient'] is not None for p in payouts.values()), refund_paid_atomic=str(refund_due), loan_repaid_atomic=str(sum(int(p['amount']) for p in repayments)), coverage_totals_atomic={key: str(sum(int(c[key]) for c in coverage.values())) for key in ('advances', 'subsidies', 'vacancies')}, final_loan=final_loan, final_default_counts=final_circle_arguments)
    return outputs, summary


def write_report(output, plan):
    schemas = json.loads((output / "tools/config/record-schemas.json").read_text())
    raw_files = sorted((output / "raw").glob("*.raw.jsonl"))
    require({path.name.removesuffix(".raw.jsonl") for path in raw_files} == set(plan["expected_scenarios"]), "scenario coverage mismatch")
    summaries = []
    folder = output / "scenarios"
    folder.mkdir(exist_ok=True)
    for path in raw_files:
        rows = [json.loads(line) for line in path.read_text().splitlines()]
        records, summary = reconcile_rows(rows, schemas)
        name = summary["scenario_id"]
        previous_hash = "0" * 64
        activity = []
        with (folder / (name + ".jsonl")).open("w") as target:
            for record in records:
                payload = {"previous_sha256": previous_hash, **record}
                previous_hash = hashlib.sha256(canonical(payload)).hexdigest()
                target.write(json.dumps({**payload, "sha256": previous_hash}, sort_keys=True) + "\n")
                row, decoded = record["raw"], record["decoded"]
                receipt = decoded["response"] if isinstance(decoded["response"], dict) else {}
                move = record["observed_transfers"][0] if record["observed_transfers"] else {}
                ledger = decoded["custody"]["accounting"]
                activity.append({"sequence": row["sequence"], "simulated_utc": utc(row["simulated_timestamp"]), "operation": row["operation"], "actor": row["actor"], "slot": decoded["arguments"].get("slot", ""), "period": receipt.get("period", decoded["arguments"].get("period", "")), "from": move.get("from", ""), "to": move.get("to", ""), "amount_usdc": money(move["amount_atomic"]) if move else money(0), "receipt_amount_usdc": money(receipt["amount"]) if "amount" in receipt else "", "principal_usdc": money(receipt["principal"]) if "principal" in receipt else "", "service_fee_usdc": money(receipt["service_fee"]) if "service_fee" in receipt else "", "controlled_usdc": money(ledger["controlled_cash"]), "pool_usdc": money(ledger["pool_cash"]), "payout_cash_usdc": money(ledger["payout_cash"]), "refund_reserved_usdc": money(ledger["refund_reserved_cash"]), "fees_collected_usdc": money(ledger["fees_collected"]), "loan_principal_usdc": money(receipt["principal"]) if row["operation"] in ("repay_loan", "loan_repayment_retry") else "", "loan_service_fees_usdc": money(receipt["service_fees"]) if "service_fees" in receipt else "", "penalties_usdc": money(receipt["penalties"]) if "penalties" in receipt else "", "daily_fees_usdc": money(receipt["daily_fees"]) if "daily_fees" in receipt else "", "interest_usdc": money(receipt["interest"]) if "interest" in receipt else "", "advance_receivable_usdc": money(ledger["advance_receivable"]), "rewards_funded_usdc": money(ledger["rewards_funded"]), "events": len(row["events"]), "mock_auths": len(row["mock_authorizations"]), "record_sha256": previous_hash})
        summary["last_record_sha256"] = previous_hash
        with (folder / (name + ".activity.csv")).open("w", newline="") as target:
            writer = csv.DictWriter(target, fieldnames=list(activity[0])); writer.writeheader(); writer.writerows(activity)
        with (folder / (name + ".members.csv")).open("w", newline="") as target:
            writer = csv.DictWriter(target, fieldnames=list(summary["participants"][0])); writer.writeheader(); writer.writerows(summary["participants"])
        lines = [f"# {name}", "", "Local SDK execution; mock USDC and mocked authorization. Addresses are synthetic and scoped to this scenario.", "", "## Roles and contracts", "", "| Role | Full address |", "|---|---|"]
        lines += [f"| {label} | `{address}` |" for label, address in summary["roles_and_contracts"].items()]
        if summary.get("scenario_kind"):
            lines += ["", "## Vacancy/default outcome", "", f"Case: `{summary['scenario_kind']}`. All {summary['payouts']} rounds settled: {summary['external_member_payouts']} external member payouts and {summary['pool_payout_recoveries']} internal pool recoveries.", "", f"Default refund paid: {money(summary['refund_paid_atomic'])} USDC. Loan repayments: {money(summary['loan_repaid_atomic'])} USDC.", "", "Final outstanding payout/refund cash, advances, fee receivables and any loan principal/interest are zero. A pre-payout replaced member does not earn a completed-circle credit."]
            if summary['default_record']:
                lines += ["", "Day-90 default snapshot (atomic money units):", "", "```json", json.dumps(summary['default_record'], indent=2), "```"]
        lines += ["", "## Members", "", "| Slot | Full address | Installment USDC | Fees USDC | Discount USDC | Paid USDC | Payout USDC | Refund USDC | Completed | Final mock USDC |", "|---:|---|---:|---:|---:|---:|---:|---:|---|---:|"]
        lines += [f"| {member['slot']} | `{member['address']}` | {member['per_installment_usdc']} | {member['service_fee_usdc']} | {member['discount_usdc']} | {member['total_paid_usdc']} | {member['payout_usdc']} | {member.get('default_refund_usdc', money(0))} | {member['completed']} | {member['final_mock_usdc']} |" for member in summary["participants"]]
        lines += ["", "## Complete chronological activity", "", "All fields, receipts, events, authorization trees and balance snapshots are in the companion JSONL; CSV includes full sender/recipient addresses. Service fee/discount columns describe the original schedule; total paid includes any loan repayments.", "", "| Seq | Simulated UTC | Activity | Slot / period | USDC moved | Pool | Payout cash |", "|---:|---|---|---|---:|---:|---:|"]
        lines += [f"| {row['sequence']} | {row['simulated_utc']} | {row['operation']} | {row['slot']} / {row['period']} | {row['amount_usdc']} | {row['pool_usdc']} | {row['payout_cash_usdc']} |" for row in activity]
        (folder / (name + ".md")).write_text("\n".join(lines) + "\n")
        summaries.append(summary)
    summary = {"status": "passed", "scope": plan["scope"], "scenarios": summaries, "scenario_count": len(summaries), "installment_count": sum(item["payments"] for item in summaries), "payout_count": sum(item["payouts"] for item in summaries), "payout_retry_count": sum(item["payout_retries"] for item in summaries), "activity_count": sum(item["operations"] for item in summaries), "external_member_payout_count": sum(item.get("external_member_payouts", item["payouts"]) for item in summaries), "pool_payout_recovery_count": sum(item.get("pool_payout_recoveries", 0) for item in summaries), "default_refund_count": sum(int(item.get("refund_paid_atomic", "0")) > 0 for item in summaries), "completed_member_count": sum(member["completed"] for item in summaries for member in item["participants"])}
    save(output / "summary.json", summary)
    lines = ["# Local full-lifecycle audit", "", plan["scope"], "", f"Result: **PASS** — {len(summaries)} scenarios, {summary['installment_count']} installments, {summary['payout_count']} payouts and {summary['payout_retry_count']} payout retries.", "", f"These settlements include {summary['external_member_payout_count']} external member payouts and {summary['pool_payout_recovery_count']} internal pool recoveries. Default refunds settled: {summary['default_refund_count']}. Completed member enrollments: {summary['completed_member_count']}.", "", "Mock USDC has seven decimals; every monetary atomic value is preserved as an integer string. Synthetic addresses have no generated signing keys. Any enrolled slot 1 is explicitly seeded with two prior completions; the vacancy case has no member in slot 1. The initial fixture snapshot includes registrations, circle creation and operator mock funding. No network state is forked and no transaction is signed or broadcast.", "", "Time jumps cover lifecycle rules; ledger sequence stays fixed, so these runs do not demonstrate TTL aging, archival recovery or real account signature validation. The selected scenario IDs declare on-time, vacant-slot-1, pre-payout-default or post-payout-default coverage. Adverse cases cover all six rounds, reserve coverage, pool recovery or refunds, and post-payout loan repayment.", "", "JSONL files contain complete requests/receipts, actual emitted protocol events, observed mocked auth trees, every actor balance and all reserve buckets after each action. Token movements are independently reconstructed from mock balance changes. Hash chains and file hashes detect changes relative to this manifest; they are not signatures or independent execution attestations.", "", "| Scenario | Payments | Payouts | Fees USDC | Rewards USDC | Final reserve USDC | Detail |", "|---|---:|---:|---:|---:|---:|---|"]
    lines += [f"| {item['scenario_id']} | {item['payments']} | {item['payouts']} | {money(item['fees_collected_atomic'])} | {money(item['rewards_funded_atomic'])} | {money(item['final_reserve_atomic'])} | [full log](scenarios/{item['scenario_id']}.md) |" for item in summaries]
    lines += ["", "Verify without rerunning contracts:", "", "```sh", f"python3 tools/scripts/local/lifecycle_audit.py verify .", "```", "", "Run that command from this extracted bundle directory. The manifest pins captured sources, schemas, artifacts and test console output. End state is derived from settled payouts, completed members and zero remaining payout/refund/advance balances; no separate close_circle operation exists."]
    (output / "README.md").write_text("\n".join(lines) + "\n")
    return summary


def verify(output):
    manifest = json.loads((output / "manifest.json").read_text())
    for name, expected in manifest["files_sha256"].items():
        require(digest(output / name) == expected, "file hash mismatch: " + name)
    schemas = json.loads((output / "tools/config/record-schemas.json").read_text())
    plan = json.loads((output / "run-plan.json").read_text())
    summaries = []
    for name in plan["expected_scenarios"]:
        raw = [json.loads(line) for line in (output / "raw" / (name + ".raw.jsonl")).read_text().splitlines()]
        expected, summary = reconcile_rows(raw, schemas)
        sealed = [json.loads(line) for line in (output / "scenarios" / (name + ".jsonl")).read_text().splitlines()]
        require(len(expected) == len(sealed), "sealed trace length mismatch")
        previous = "0" * 64
        for source, row in zip(expected, sealed):
            expected_hash = row.pop("sha256")
            require(row == {"previous_sha256": previous, **source}, "raw/enriched record mismatch")
            require(hashlib.sha256(canonical(row)).hexdigest() == expected_hash, "record chain mismatch")
            previous = expected_hash
        summary["last_record_sha256"] = previous
        summaries.append(summary)
    recorded = json.loads((output / "summary.json").read_text())
    require(sorted(recorded["scenarios"], key=lambda item: item["scenario_id"]) == sorted(summaries, key=lambda item: item["scenario_id"]) and recorded["status"] == "passed", "summary mismatch")
    print(f"VERIFIED {len(summaries)} scenarios; all source-file hashes, record chains, cash movements, rate schedules, completions and terminal liabilities reconcile.")
    return recorded


def run(args):
    output = Path(args.output).resolve() if args.output else ROOT / "target/local-lifecycle-audit" / (dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + uuid.uuid4().hex[:8])
    output.mkdir(parents=True, exist_ok=False)
    expected = [f"{args.mode}-{duration}m-{amount}usdc-2028-02-{day:02d}" for duration in RATES for day in (1, 15) for amount in (180, 240, 300)]
    adverse = [f"{args.mode}-6m-180usdc-2028-02-01-{kind}" for kind in ADVERSE_CASES]
    expected = (expected if args.suite != "adverse" else []) + (adverse if args.suite != "on-time" else [])
    if args.scenario:
        require(args.scenario in expected, "unknown scenario selector")
        expected = [args.scenario]
    plan = {"scope": "Fresh isolated SDK full-lifecycle test using standard $180/$240/$300 amounts; mock USDC and mocked authorization, no chain fork or live broadcast.", "mode": args.mode, "suite": args.suite, "expected_scenarios": expected, "created_at": dt.datetime.now(dt.timezone.utc).isoformat(), "source_base_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(), "source_note": "Captured worktree sources include the audit instrumentation; this is not claimed to be an unmodified committed-tree build.", "artifacts": {}}
    source_paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "scripts/build.sh", ROOT / "config/toolchain.env", ROOT / "config/assets/testnet.rs", *sorted((ROOT / "contracts").glob("*/Cargo.toml")), *sorted((ROOT / "contracts").glob("*/src/*.rs"))]
    for path in source_paths:
        destination = output / "sources" / path.relative_to(ROOT);destination.parent.mkdir(parents=True, exist_ok=True);shutil.copyfile(path, destination)
    for name in ("record-schemas.json", "abi-results.json", "abi-aliases.json", "event-schemas.json", "error-codes.json"):
        destination = output / "tools/config" / name;destination.parent.mkdir(parents=True, exist_ok=True);shutil.copyfile(ROOT / "config" / name, destination)
    for name in ("scripts/local/lifecycle_audit.py", "scripts/ops/rosca_ops.py"):
        destination = output / "tools" / name;destination.parent.mkdir(parents=True, exist_ok=True);shutil.copyfile(ROOT / name, destination)
    release = json.loads((ROOT / "config/testnet-release.json").read_text())
    plan["artifact_source_commit"] = release["source_commit"]
    plan["artifact_provenance"] = "Prebuilt standard release bytes are checked against the existing release manifest. Captured worktree sources supply the current host harness/native reference; no new WASM build is claimed."
    (output / "artifacts").mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "config/testnet-release.json", output / "artifacts/release-manifest.json")
    for file, key in (("rosca.wasm", "wasm_sha256"), ("rosca_reserve.wasm", "reserve_wasm_sha256"), ("rosca_loans.wasm", "loans_wasm_sha256")):
        path = ROOT / "target/wasm32v1-none/release" / file
        require(digest(path) == release[key], "standard release artifact mismatch: " + file)
        destination = output / "artifacts" / file;destination.parent.mkdir(exist_ok=True);shutil.copyfile(path, destination)
        plan["artifacts"][file] = {"sha256": digest(path), "bytes": path.stat().st_size}
    command = ["cargo", "test", "-p", "rosca", "--offline", "--locked", TESTS[args.mode], "--"]
    if args.mode == "wasm":
        command += ["--ignored"]
    command += ["--exact", "--nocapture", "--test-threads=1"]
    plan["command"] = command
    plan["tool_versions"] = {tool: subprocess.check_output([tool, "--version"], cwd=ROOT, text=True).strip() for tool in ("rustc", "cargo", "stellar")}
    save(output / "run-plan.json", plan)
    environment = os.environ.copy()
    for name in ("ROSCA_TEST_RELEASE_WASM", "ROSCA_LOCAL_AUDIT_SCENARIO", "ROSCA_LOCAL_AUDIT_SUITE"):
        environment.pop(name, None)
    environment["ROSCA_LOCAL_AUDIT_DIR"] = str(output / "raw")
    environment["ROSCA_LOCAL_AUDIT_SUITE"] = args.suite
    if args.scenario:
        environment["ROSCA_LOCAL_AUDIT_SCENARIO"] = args.scenario
    print("Audit output:", output, flush=True)
    with (output / "cargo-test.log").open("w") as log:
        process = subprocess.Popen(command, cwd=ROOT, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        for line in process.stdout:
            log.write(line);log.flush()
            if "LOCAL_LIFECYCLE_PASS" in line or line.startswith("test result:"):
                print(line.rstrip(), flush=True)
        code = process.wait()
    if code:
        print("\n".join((output / "cargo-test.log").read_text().splitlines()[-45:]), file=sys.stderr)
        raise RuntimeError("contract test failed; incomplete logs retained, no passing manifest produced")
    for source in source_paths:
        require(digest(source) == digest(output / "sources" / source.relative_to(ROOT)), "source changed during run")
    require(digest(Path(__file__)) == digest(output / "tools/scripts/local/lifecycle_audit.py"), "audit program changed during run")
    publish(output, plan)


def publish(output, plan):
    summary = write_report(output, plan)
    files = {str(path.relative_to(output)): digest(path) for path in sorted(output.rglob("*")) if path.is_file() and path != output / "manifest.json"}
    manifest = {"schema_version": 1, "status": "verification_pending", "scope": plan["scope"], "files_sha256": files}
    save(output / "manifest.json", manifest)
    verify(output)
    manifest["status"] = "passed"
    save(output / "manifest.json", manifest)
    archive = output.with_suffix(".zip")
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
        for path in sorted(output.rglob("*")):
            if path.is_file():bundle.write(path, path.relative_to(output))
    latest = {"output": str(output.relative_to(ROOT)) if output.is_relative_to(ROOT) else str(output), "archive": str(archive.relative_to(ROOT)) if archive.is_relative_to(ROOT) else str(archive), "archive_sha256": digest(archive), "manifest_sha256": digest(output / "manifest.json"), "scenario_count": summary["scenario_count"], "installment_count": summary["installment_count"], "payout_count": summary["payout_count"], "status": "passed"}
    save(ROOT / "target/local-lifecycle-audit/latest.json", latest)
    print(json.dumps(latest, indent=2), flush=True)


def finalize_report(output):
    """Recover report generation after successful tests without replaying them."""
    require(not output.with_suffix(".zip").exists(), "refusing to rewrite an already published audit archive")
    plan = json.loads((output / "run-plan.json").read_text())
    console = (output / "cargo-test.log").read_text()
    require("test result: ok. 1 passed; 0 failed;" in console, "no successful contract test result")
    for source in (output / "sources").rglob("*"):
        if source.is_file():
            require(digest(source) == digest(ROOT / source.relative_to(output / "sources")), "contract test source changed after execution")
    target = output / "tools/scripts/local/lifecycle_audit.py"
    original_hash = digest(target)
    if original_hash != digest(Path(__file__)):
        original = target.with_name("lifecycle_audit.initial.py")
        require(not original.exists(), "original verifier snapshot already exists; review recovery state")
        shutil.copyfile(target, original)
        shutil.copyfile(Path(__file__), target)
    save(output / "report-finalization.json", {"finalized_at": dt.datetime.now(dt.timezone.utc).isoformat(), "original_reporter_sha256": original_hash, "final_reporter_sha256": digest(target), "contract_tests_repeated": False, "note": "Recovered report generation after a scenario-summary ordering mismatch. Original raw contract logs, console, artifacts and contract source snapshots are retained unchanged; original reporter preserved separately."})
    publish(output, plan)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    execute = commands.add_parser("run")
    execute.add_argument("--mode", choices=tuple(TESTS), default="wasm")
    execute.add_argument("--output")
    execute.add_argument("--suite", choices=("all", "on-time", "adverse"), default="all", help="all: 18 on-time cases plus three $180/six-month vacancy/default cases")
    execute.add_argument("--scenario", help="explicit single-case probe within the selected suite")
    check = commands.add_parser("verify")
    check.add_argument("output")
    recover = commands.add_parser("finalize-report", help="finish an unpublished report after successful contract tests; does not rerun them")
    recover.add_argument("output")
    args = parser.parse_args()
    try:
        if args.command == "run":run(args)
        elif args.command == "finalize-report":finalize_report(Path(args.output).resolve())
        else:verify(Path(args.output).resolve())
    except (ValueError, RuntimeError, OSError) as error:
        print("ERROR:", error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
