//! Custody ledger validation and exact payout/refund debit transitions.
//!
//! These calculations do not inspect token balances, transfer tokens, authorize
//! callers, identify installments, enforce idempotency, or establish due state.
//! Production callers must validate those conditions, persist matching
//! installment records, and perform the corresponding token transfers atomically.
//! No method in this module is an exported contract mutator.

use soroban_sdk::contracttype;

use crate::Error;

// Detached accounting readout, in seven-decimal USDC atomic units.
//
// Only the four funded cash buckets participate in the controlled-cash
// equality. Receivables are noncash claims; collected fees and funded rewards
// are cumulative audit counters, rather than additional cash balances.
// Pool-funded discounts are excluded from actual-member-payment refund credit.
// Reserved reward cash earmarks discount funding, not a separate member payment.
#[contracttype]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AccountingSnapshot {
    pub controlled_cash: i128,
    pub payout_cash: i128,
    pub pool_cash: i128,
    pub reward_reserved_cash: i128,
    pub refund_reserved_cash: i128,
    pub advance_receivable: i128,
    pub unpaid_fee_receivable: i128,
    pub fees_collected: i128,
    pub rewards_funded: i128,
}

// Immutable arithmetic ledger with private balances.
//
// Every operation returns a replacement ledger; an error leaves the original
// untouched. Cash receipts are assumptions supplied by a future caller, not
// proof that the contract controls the corresponding tokens.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ledger {
    balances: AccountingSnapshot,
}

impl Ledger {
    // Restore only contract-owned bookkeeping and check it before use.
    // Every exported mutation requires authorization by the immutable bound core.
    pub(crate) fn from_snapshot(balances: AccountingSnapshot) -> Result<Self, Error> {
        let ledger = Self { balances };
        ledger.reconcile()?;
        Ok(ledger)
    }

    // Return a detached readout. Editing it cannot change this ledger.
    pub fn snapshot(&self) -> AccountingSnapshot {
        self.balances.clone()
    }

    // Check nonnegative balances and the funded-cash equality.
    // This checks bookkeeping only, without consulting an actual token balance.
    pub fn reconcile(&self) -> Result<(), Error> {
        let balances = &self.balances;
        if [
            balances.controlled_cash,
            balances.payout_cash,
            balances.pool_cash,
            balances.reward_reserved_cash,
            balances.refund_reserved_cash,
            balances.advance_receivable,
            balances.unpaid_fee_receivable,
            balances.fees_collected,
            balances.rewards_funded,
        ]
        .iter()
        .any(|amount| *amount < 0)
        {
            return Err(Error::AccountingInvariant);
        }

        let funded = add(balances.payout_cash, balances.pool_cash)?;
        let funded = add(funded, balances.reward_reserved_cash)?;
        let funded = add(funded, balances.refund_reserved_cash)?;
        if funded != balances.controlled_cash {
            return Err(Error::AccountingInvariant);
        }
        Ok(())
    }

    // Book an actual outgoing payment of already-reserved refund cash.
    //
    // This does not determine eligibility or a recipient and cannot substitute
    // for a successful token transfer. The caller must consume the matching
    // member refund liability once and transfer exactly this reserved amount.
    pub fn settle_reserved_refund(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.refund_reserved_cash {
            return Err(Error::AccountingInvariant);
        }

        let mut next = self.clone();
        next.balances.refund_reserved_cash = subtract(next.balances.refund_reserved_cash, amount)?;
        next.balances.controlled_cash = subtract(next.balances.controlled_cash, amount)?;
        next.finish()
    }

    pub(crate) fn settle_payout(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.payout_cash {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.controlled_cash = subtract(next.balances.controlled_cash, amount)?;
        next.balances.payout_cash = subtract(next.balances.payout_cash, amount)?;
        next.finish()
    }

    fn finish(self) -> Result<Self, Error> {
        self.reconcile()?;
        Ok(self)
    }
}

fn positive(amount: i128) -> Result<(), Error> {
    if amount <= 0 {
        return Err(Error::InvalidAmount);
    }
    Ok(())
}

fn add(balance: i128, amount: i128) -> Result<i128, Error> {
    balance.checked_add(amount).ok_or(Error::ArithmeticOverflow)
}

fn subtract(balance: i128, amount: i128) -> Result<i128, Error> {
    balance.checked_sub(amount).ok_or(Error::ArithmeticOverflow)
}
