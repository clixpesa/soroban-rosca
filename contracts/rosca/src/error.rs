use soroban_sdk::contracterror;

/// Stable public error codes for the read-only rules interface.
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
}
