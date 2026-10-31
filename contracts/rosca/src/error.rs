use soroban_sdk::contracterror;

/// Stable public error codes for rules, accounting, calendars, and circle records.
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
    /// Date is invalid or outside the supported Gregorian range (1970..=9999).
    InvalidDate = 10,
    /// A start cohort must fall on the 1st or 15th of its month.
    InvalidCohort = 11,
    /// No circle has been created under this identifier.
    CircleNotFound = 12,
    /// A circle identifier is already bound to different creation parameters.
    CircleConflict = 13,
    /// A new circle cannot be created at or after its join cutoff.
    EnrollmentClosed = 14,
    /// The constructor has not configured a circle-creation operator.
    NotInitialized = 15,
    /// Operator initialization cannot overwrite an existing configuration.
    AlreadyInitialized = 16,
}
