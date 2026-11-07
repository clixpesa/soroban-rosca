//! Compact event envelope. Financial identities and payload positions are
//! specified in config/event-schemas.json; full records remain queryable.
use soroban_sdk::{contractevent, Env, IntoVal, Symbol, Val, Vec};
#[contractevent(topics=["rosca"],data_format="vec")]
pub struct ProtocolEvent {
    #[topic]
    pub kind: Symbol,
    #[topic]
    pub identities: Val,
    pub data: Val,
}
pub fn emit(env: &Env, kind: &str, identities: Vec<Val>, data: Vec<Val>) {
    ProtocolEvent {
        kind: Symbol::new(env, kind),
        identities: identities.into_val(env),
        data: data.into_val(env),
    }
    .publish(env)
}
