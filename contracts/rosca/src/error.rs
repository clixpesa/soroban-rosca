use soroban_sdk::contracterror;

/// Stable public error codes for rules and accounting calculations.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Duration must be 6, 10, or 12 months.
    InvalidDuration = 1,
    /// Payout must be a whole $60 multiple from $180 through $24,000.
    InvalidPayout = 2,
    /// Slots are numbered from 1 through the circle duration.
    InvalidSlot = 3,
    /// Installment periods are numbered from 1 through the schedule length.
    InvalidPeriod = 4,
    /// Monetary inputs must be nonnegative (or positive when funds move).
    InvalidAmount = 5,
    /// A checked atomic-unit calculation exceeded the i128 range.
    ArithmeticOverflow = 6,
    /// Spendable pool cash cannot fund the requested reallocation.
    InsufficientPool = 7,
    /// A recovery cannot exceed the corresponding outstanding receivable.
    InsufficientReceivable = 8,
    /// Cash buckets or installment components do not reconcile.
    AccountingInvariant = 9,
}
