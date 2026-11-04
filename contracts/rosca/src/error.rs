use soroban_sdk::contracterror;

/// Stable public error codes for rules, accounting, circles, custody, and claims.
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
    /// A checked amount, timestamp, or version calculation exceeded its range.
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
    /// A required constructor-owned configuration or ledger is absent.
    NotInitialized = 15,
    /// Initialization cannot overwrite an existing configuration or ledger.
    AlreadyInitialized = 16,
    /// The current network is outside the reviewed asset allowlist.
    UnsupportedNetwork = 17,
    /// The token is not the reviewed network's seven-decimal USDC SAC.
    InvalidAsset = 18,
    /// The operator cannot be this contract, which would make deposits self-transfers.
    InvalidOperator = 19,
    /// A reserve top-up ID is already bound to a different request.
    TopUpConflict = 20,
    /// No reserve top-up has been recorded under this identifier.
    TopUpNotFound = 21,
    /// The actual token balance is below recorded controlled cash.
    InsufficientBacking = 22,
    /// The token balance did not increase by exactly the requested amount.
    TokenBalanceMismatch = 23,
    /// The three initial role accounts must be distinct and external to this contract.
    InvalidRoleConfiguration = 24,
    /// The guardian has paused acceptance of new enrollment.
    EnrollmentPaused = 25,
    /// The supplied actor lacks authority for this operation.
    Unauthorized = 26,
    /// No assessment has been recorded for this member.
    AssessmentNotFound = 27,
    /// An assessment version is already bound to different claims or issuer.
    AssessmentConflict = 28,
    /// A new version must immediately follow the current member version.
    AssessmentVersionMismatch = 29,
    /// Assessment metadata or its validity interval is invalid.
    InvalidAssessment = 30,
    /// The current assessment is outside its validity interval.
    AssessmentExpired = 31,
    /// The current assessment has been individually revoked.
    AssessmentRevoked = 32,
    /// The current assessment does not mark the member eligible.
    AssessmentIneligible = 33,
}
