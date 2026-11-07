use soroban_sdk::contracterror;

/// Stable public error codes for rules, accounting, circles, custody, and claims.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    RefundBatchNotFound = 500,
    RefundUnassigned = 501,
    RefundNotSettled = 502,
    RefundDiscoveryBusy = 503,
    RefundCancelled = 504,
    RefundAlreadySettled = 505,
    LoanNotFound = 600,
    LoanCatchUpRequired = 601,
    LoanRepaymentBatchRequired = 602,
    DefaultNotFound = 410,
    DefaultNotDue = 411,
    PayoutNotFound = 400,
    PayoutNotDue = 401,
    ConversionRequired = 402,
    GroupNotFound = 300,
    GroupIncomplete = 301,
    GroupUnderfunded = 302,
    DeadlineNotElapsed = 303,
    InvalidBatch = 304,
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
    /// The expected role holder no longer matches current authority.
    RoleConflict = 34,
    /// The requested proposal is no longer the pending administrator handover.
    NoPendingHandover = 35,
    /// No administrator handover exists under this identifier.
    HandoverNotFound = 36,
    /// A handover identifier is already bound to different participants.
    HandoverConflict = 37,
    /// No enrollment exists under this identifier.
    EnrollmentNotFound = 38,
    /// An enrollment identifier is already bound to a different join request.
    EnrollmentConflict = 39,
    /// The enrollment is no longer a current member position.
    EnrollmentInactive = 40,
    /// The circle has not reached its scheduled opening.
    EnrollmentNotStarted = 41,
    /// Another current enrollment occupies this slot.
    SlotOccupied = 42,
    /// The member already holds another slot in this circle.
    AlreadyEnrolled = 43,
    /// Slot 1 requires two objectively fully paid circles.
    InsufficientHistory = 44,
    /// Combined scheduled obligations exceed current monthly capacity.
    CapacityExceeded = 45,
    /// An unpaid scheduled installment has reached its deadline.
    MemberInArrears = 46,
    /// Joining after the exit deadline requires explicit binding-join acceptance.
    BindingConsentRequired = 47,
    /// The inclusive voluntary-exit deadline has passed.
    ExitClosed = 48,
    /// The circle is cancelled and cannot receive further contributions.
    CircleCancelled = 49,
    /// At least three actual vacancies at cutoff require cancellation.
    CircleUnderfilled = 50,
    /// The circle does not meet the mandatory underfilled-cancellation condition.
    CancellationNotRequired = 51,
    /// Contribution collection cannot begin before the cohort timestamp.
    ContributionsNotStarted = 52,
    /// This enrollment has reached an unpaid deadline; later-phase processing is required.
    DeadlineProcessingRequired = 53,
    /// Full payment of all scheduled installments is required for completion.
    InstallmentsOutstanding = 54,
    /// Completion or underfilled cancellation cannot be finalized before cutoff.
    EnrollmentStillOpen = 55,
    /// No finalized eligible-circle activation exists under this identifier.
    CircleNotActive = 56,
    /// No enrollment refund settlement receipt exists under this identifier.
    EnrollmentRefundNotFound = 57,
    /// A payment request ID is bound to different installment parameters.
    PaymentConflict = 100,
    /// No payment request exists under this identity.
    PaymentNotFound = 101,
}
