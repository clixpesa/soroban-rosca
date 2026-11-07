//! Shared positional loan records and core-to-manager allocation messages.
use soroban_sdk::{Address, BytesN, Vec};
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterestCharge {
    pub period: u64,
    pub due_at: u64,
    pub base: i128,
    pub amount: i128,
    pub paid: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    pub enrollment_id: BytesN<32>,
    pub default_at: u64,
    pub initial_principal: i128,
    pub principal: i128,
    pub periods: u64,
    pub interest_carry: i128,
    pub interest_owed: i128,
    pub interest_cursor: u64,
    pub principal_paid: i128,
    pub charges_paid: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanRepayment {
    pub id: BytesN<32>,
    pub enrollment_id: BytesN<32>,
    pub amount: i128,
    pub principal: i128,
    pub service_fees: i128,
    pub penalties: i128,
    pub daily_fees: i128,
    pub interest: i128,
    pub paid_at: u64,
}}

crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanDue {
    pub period: u32,
    pub due_at: u64,
    pub principal: i128,
    pub service_fee: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanChargeDue {
    pub index: u32,
    pub kind: u32,
    pub episode: u32,
    pub ordinal: u32,
    pub due_at: u64,
    pub remaining: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanPart {
    pub index: u32,
    pub amount: i128,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanPaymentRequest {
    pub id: BytesN<32>,
    pub enrollment_id: BytesN<32>,
    pub member: Address,
    pub amount: i128,
    pub dues: Vec<LoanDue>,
    pub charges: Vec<LoanChargeDue>,
}}
crate::compact_record! {
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoanPlan {
    pub receipt: LoanRepayment,
    pub principal: Vec<LoanPart>,
    pub service_fees: Vec<LoanPart>,
    pub charges: Vec<LoanPart>,
}}
