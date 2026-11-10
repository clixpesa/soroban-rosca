//! Optional local-test trace. This module is never part of a contract WASM.
extern crate std;

use crate::test::{Fixture, UNIT};
use serde_json::{json, Value};
use soroban_sdk::{
    testutils::{AuthorizedFunction, AuthorizedInvocation, Events as _, Ledger as _},
    xdr::ScVal,
    Address, Env, FromVal, IntoVal, Val,
};
use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
    string::{String, ToString},
    vec::Vec,
};

pub fn wire<T: IntoVal<Env, Val>>(env: &Env, value: T) -> Value {
    serde_json::to_value(ScVal::from_val(env, &value.into_val(env))).unwrap()
}

fn address(value: &Address) -> String {
    value.to_string().to_string()
}

fn authorization(env: &Env, invocation: &AuthorizedInvocation) -> Value {
    let function = match &invocation.function {
        AuthorizedFunction::Contract((contract, name, arguments)) => json!({
            "contract": address(contract), "function": name.to_string(),
            "arguments": wire(env, arguments.clone()),
        }),
        AuthorizedFunction::CreateContractHostFn(arguments) => {
            json!({"create_contract": serde_json::to_value(arguments).unwrap()})
        }
        AuthorizedFunction::CreateContractV2HostFn(arguments) => {
            json!({"create_contract_v2": serde_json::to_value(arguments).unwrap()})
        }
    };
    json!({"function": function, "sub_invocations": invocation.sub_invocations.iter().map(|child| authorization(env, child)).collect::<Vec<_>>()})
}

pub struct Audit {
    file: Option<File>,
    scenario: String,
    sequence: u32,
    actors: Vec<(String, Address)>,
    minted: i128,
}

impl Audit {
    pub fn new(f: &Fixture, scenario: String) -> Self {
        let file = std::env::var_os("ROSCA_LOCAL_AUDIT_DIR").map(|directory| {
            let path = PathBuf::from(directory);
            fs::create_dir_all(&path).unwrap();
            File::create_new(path.join(std::format!("{scenario}.raw.jsonl"))).unwrap()
        });
        Self {
            file,
            scenario,
            sequence: 0,
            actors: std::vec![
                ("administrator_operator".into(), f.operator.clone()),
                ("assessor".into(), f.assessor.clone()),
                ("guardian".into(), f.guardian.clone()),
                ("core".into(), f.contract.clone()),
                ("reserve".into(), f.vault.clone()),
                ("loans".into(), f.loans.clone()),
            ],
            // The existing fixture bootstraps the operator before this trace.
            minted: 1_000_000 * UNIT,
        }
    }

    pub fn add_member(&mut self, slot: u32, member: &Address) {
        if !self.actors.iter().any(|(_, actor)| actor == member) {
            self.actors
                .push((std::format!("member_slot_{slot}"), member.clone()));
        }
    }

    pub fn minted_member(&mut self) {
        self.minted += 1_000_000 * UNIT;
    }

    pub fn record(
        &mut self,
        f: &Fixture,
        operation: &str,
        actor: Option<&Address>,
        arguments: Value,
        response_type: &str,
        response: Value,
        capture_invocation: bool,
    ) {
        let Some(file) = self.file.as_mut() else {
            return;
        };
        // Capture first: subsequent contract reads replace invocation evidence.
        // Clock/setup rows never reuse an earlier call's events or auths.
        let events = if capture_invocation {
            serde_json::to_value(f.env.events().all().events()).unwrap()
        } else {
            json!([])
        };
        let auths =
            if capture_invocation {
                f.env.auths().iter().map(|(who, invocation)| json!({
                "address": address(who), "invocation": authorization(&f.env, invocation),
            })).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
        let mut supply = 0i128;
        let balances = self.actors.iter().map(|(label, owner)| {
            let amount = f.balance(owner);
            assert!(amount >= 0);
            supply += amount;
            json!({"label": label, "address": address(owner), "amount_atomic": amount.to_string()})
        }).collect::<Vec<_>>();
        assert_eq!(
            supply, self.minted,
            "mock supply must reconcile after every recorded action"
        );
        let custody = f.client().custody();
        assert_eq!(custody.backing_shortfall, 0);
        assert_eq!(custody.unallocated_cash, 0);
        let row = json!({
            "schema_version": 1, "scenario_id": self.scenario,
            "sequence": self.sequence, "operation": operation,
            "actor": actor.map(address), "arguments": arguments,
            "response_type": response_type, "response": response,
            "simulated_timestamp": f.env.ledger().timestamp(),
            "ledger_sequence": f.env.ledger().sequence(),
            "protocol_version": f.env.ledger().get().protocol_version,
            "events": events, "mock_authorizations": auths,
            "balances": balances, "mock_supply_atomic": self.minted.to_string(),
            "custody": wire(&f.env, custody),
        });
        serde_json::to_writer(&mut *file, &row).unwrap();
        writeln!(file).unwrap();
        file.flush().unwrap();
        self.sequence += 1;
    }

    pub fn finish(&mut self, f: &Fixture, summary: Value) {
        self.record(
            f,
            "scenario_completed",
            None,
            summary,
            "()",
            Value::Null,
            false,
        );
        std::println!("LOCAL_LIFECYCLE_PASS {}", self.scenario);
    }
}
