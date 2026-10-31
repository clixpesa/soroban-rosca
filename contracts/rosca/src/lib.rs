#![no_std]

//! Read-only RoSCA rules. Enrollment, accounting, and transfers are not yet implemented.

pub mod error;
pub mod rules;

use soroban_sdk::{contract, contractimpl, Env, Vec};

pub use error::Error;
pub use rules::{CircleTemplate, SlotTerms};

#[contract]
pub struct RoscaContract;

#[contractimpl]
impl RoscaContract {
    /// Return the fixed full-circle totals for a valid duration, payout, and slot.
    /// All amounts use seven-decimal USDC atomic units.
    pub fn terms(duration_months: u32, payout_amount: i128, slot: u32) -> Result<SlotTerms, Error> {
        rules::terms(duration_months, payout_amount, slot)
    }

    /// Return the nine launch amount/duration templates without creating circles.
    pub fn launch_templates(env: Env) -> Vec<CircleTemplate> {
        rules::launch_templates(&env)
    }
}
