//! Arithmetic-only bookkeeping for future atomic payment operations.
//!
//! These calculations do not inspect token balances, transfer tokens, authorize
//! callers, identify installments, enforce idempotency, or establish due state.
//! Production callers must validate those conditions, persist matching
//! installment records, and perform the corresponding token transfers atomically.
//! No method in this module is an exported contract mutator.

use soroban_sdk::contracttype;

use crate::{Error, Installment};

/// Detached accounting readout, in seven-decimal USDC atomic units.
///
/// Only the four funded cash buckets participate in the controlled-cash
/// equality. Receivables are noncash claims; collected fees and funded rewards
/// are cumulative audit counters, rather than additional cash balances.
/// Pool-funded discounts are excluded from actual-member-payment refund credit.
/// Reserved reward cash earmarks discount funding, not a separate member payment.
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

/// Immutable arithmetic ledger with private balances.
///
/// Every operation returns a replacement ledger; an error leaves the original
/// untouched. Cash receipts are assumptions supplied by a future caller, not
/// proof that the contract controls the corresponding tokens.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ledger {
    balances: AccountingSnapshot,
}

impl Ledger {
    /// Restore only contract-owned bookkeeping and check it before use.
    /// No exported entry point accepts a caller-supplied snapshot.
    pub(crate) fn from_snapshot(balances: AccountingSnapshot) -> Result<Self, Error> {
        let ledger = Self { balances };
        ledger.reconcile()?;
        Ok(ledger)
    }

    /// Return a detached readout. Editing it cannot change this ledger.
    pub fn snapshot(&self) -> AccountingSnapshot {
        self.balances.clone()
    }

    /// Check nonnegative balances and the funded-cash equality.
    /// This checks bookkeeping only, without consulting an actual token balance.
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

    /// Book actual incoming reserve cash without creating member credit.
    pub fn top_up(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        let mut next = self.clone();
        next.balances.controlled_cash = add(next.balances.controlled_cash, amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, amount)?;
        next.finish()
    }

    /// Receive actual partial member components, including a zero-principal
    /// rounding increment. Identity and cumulative allocation belong to caller.
    pub(crate) fn receive_components(
        &self,
        principal: i128,
        fee: i128,
        refundable: bool,
    ) -> Result<Self, Error> {
        self.reconcile()?;
        if principal < 0 || fee < 0 {
            return Err(Error::InvalidAmount);
        }
        let cash = add(principal, fee)?;
        positive(cash)?;
        let mut next = self.clone();
        next.balances.controlled_cash = add(next.balances.controlled_cash, cash)?;
        if refundable {
            next.balances.refund_reserved_cash = add(next.balances.refund_reserved_cash, cash)?;
        } else {
            next.balances.payout_cash = add(next.balances.payout_cash, principal)?;
            next.balances.pool_cash = add(next.balances.pool_cash, fee)?;
            next.balances.fees_collected = add(next.balances.fees_collected, fee)?;
        }
        next.finish()
    }

    /// Release identified actual escrow components once refund rights end.
    pub(crate) fn release_components(&self, principal: i128, fee: i128) -> Result<Self, Error> {
        self.reconcile()?;
        if principal < 0 || fee < 0 {
            return Err(Error::InvalidAmount);
        }
        let cash = add(principal, fee)?;
        positive(cash)?;
        if cash > self.balances.refund_reserved_cash {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.refund_reserved_cash = subtract(next.balances.refund_reserved_cash, cash)?;
        next.balances.payout_cash = add(next.balances.payout_cash, principal)?;
        next.balances.pool_cash = add(next.balances.pool_cash, fee)?;
        next.balances.fees_collected = add(next.balances.fees_collected, fee)?;
        next.finish()
    }

    /// Receive one full installment while its actual member payment is refundable.
    ///
    /// All received cash, including the fee component, remains refund-reserved.
    /// This neither consumes a pool-funded discount nor recognizes collected
    /// fees or funded rewards. The caller must bind the receipt to one unpaid
    /// member installment and establish the actual authorized token receipt.
    pub fn escrow_installment(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        positive(installment.member_amount)?;

        let mut next = self.clone();
        next.balances.controlled_cash =
            add(next.balances.controlled_cash, installment.member_amount)?;
        next.balances.refund_reserved_cash = add(
            next.balances.refund_reserved_cash,
            installment.member_amount,
        )?;
        next.finish()
    }

    /// Reclassify a previously escrowed full installment after refunds cease.
    ///
    /// No tokens are received here: controlled cash stays unchanged. The exact
    /// member amount leaves refund reserve, while base payout funding, collected
    /// fees, and any pool subsidy follow the regular installment allocation.
    /// The caller must prove that this installment's escrow is still present,
    /// that its enrollment refund rights ended, and that release occurs once.
    pub fn release_escrowed_installment(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        positive(installment.member_amount)?;
        if installment.member_amount > self.balances.refund_reserved_cash {
            return Err(Error::AccountingInvariant);
        }
        if installment.reward_amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }

        let mut next = self.clone();
        next.balances.refund_reserved_cash = subtract(
            next.balances.refund_reserved_cash,
            installment.member_amount,
        )?;
        next.balances.payout_cash = add(next.balances.payout_cash, installment.base_amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, installment.fee_amount)?;
        next.balances.pool_cash = subtract(next.balances.pool_cash, installment.reward_amount)?;
        next.balances.fees_collected = add(next.balances.fees_collected, installment.fee_amount)?;
        next.balances.rewards_funded =
            add(next.balances.rewards_funded, installment.reward_amount)?;
        next.finish()
    }

    /// Release only the cash actually paid by a member after enrollment refunds
    /// cease. Scheduled pool-funded discounts remain a separate funding need.
    ///
    /// Controlled cash stays unchanged. Member-funded contribution principal
    /// enters payout cash and collected fees enter pool cash. This never consumes
    /// reserve liquidity or reports an unfunded discount as funded. The caller
    /// must release the identified installment's escrow only once and retain its
    /// scheduled reward requirement for later fully funded deadline processing.
    pub fn release_member_escrow(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        positive(installment.member_amount)?;
        if installment.member_amount > self.balances.refund_reserved_cash {
            return Err(Error::AccountingInvariant);
        }

        let member_principal = subtract(installment.base_amount, installment.reward_amount)?;
        let mut next = self.clone();
        next.balances.refund_reserved_cash = subtract(
            next.balances.refund_reserved_cash,
            installment.member_amount,
        )?;
        next.balances.payout_cash = add(next.balances.payout_cash, member_principal)?;
        next.balances.pool_cash = add(next.balances.pool_cash, installment.fee_amount)?;
        next.balances.fees_collected = add(next.balances.fees_collected, installment.fee_amount)?;
        next.finish()
    }

    /// Book an actual outgoing payment of already-reserved refund cash.
    ///
    /// This does not determine eligibility or a recipient and cannot substitute
    /// for a successful token transfer. The caller must consume the matching
    /// member refund liability once and transfer exactly this reserved amount.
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

    /// Book one complete, previously unfunded regular member payment.
    ///
    /// The member's cash and the scheduled pool subsidy fund the base payout
    /// amount; collected service fees enter pool cash. Pool-funded rewards are
    /// recorded separately and excluded from member-paid refund credit.
    /// The caller must reject partial payments, duplicate payments, and using
    /// this operation for an installment already covered by an advance.
    pub fn fund_installment(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        if installment.reward_amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }

        let mut next = self.clone();
        next.balances.controlled_cash =
            add(next.balances.controlled_cash, installment.member_amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, installment.base_amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, installment.fee_amount)?;
        next.balances.pool_cash = subtract(next.balances.pool_cash, installment.reward_amount)?;
        next.balances.fees_collected = add(next.balances.fees_collected, installment.fee_amount)?;
        next.balances.rewards_funded =
            add(next.balances.rewards_funded, installment.reward_amount)?;
        next.finish()
    }

    /// Book a complete member payment without requiring the pool subsidy now.
    ///
    /// Only actual member cash enters controlled cash: contribution principal
    /// funds payouts, while the embedded fee enters pool cash. The caller must
    /// retain any scheduled reward as an unfunded requirement, without borrower
    /// debt or member-paid refund credit, until a later funding operation.
    /// Reject duplicate or already-covered installments before using this path.
    pub fn fund_member_installment(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        positive(installment.member_amount)?;

        let member_principal = subtract(installment.base_amount, installment.reward_amount)?;
        let mut next = self.clone();
        next.balances.controlled_cash =
            add(next.balances.controlled_cash, installment.member_amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, member_principal)?;
        next.balances.pool_cash = add(next.balances.pool_cash, installment.fee_amount)?;
        next.balances.fees_collected = add(next.balances.fees_collected, installment.fee_amount)?;
        next.finish()
    }

    /// Book complete pool coverage of one previously unfunded installment.
    ///
    /// Pool cash funds the base payout amount. The scheduled member pay-in
    /// remains owed through a payout-funding advance receivable and a separate
    /// unpaid fee receivable; the scheduled subsidy adds no member debt.
    /// No service fee is collected and no member-paid refund credit is created.
    /// The caller must reject installments already member-funded or covered and
    /// persist the unique installment record atomically with this replacement.
    pub fn cover_installment(&self, installment: &Installment) -> Result<Self, Error> {
        self.reconcile()?;
        validate_installment(installment)?;
        if installment.base_amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }

        let advance = subtract(installment.base_amount, installment.reward_amount)?;
        let mut next = self.clone();
        next.balances.pool_cash = subtract(next.balances.pool_cash, installment.base_amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, installment.base_amount)?;
        next.balances.advance_receivable = add(next.balances.advance_receivable, advance)?;
        next.balances.unpaid_fee_receivable =
            add(next.balances.unpaid_fee_receivable, installment.fee_amount)?;
        next.balances.rewards_funded =
            add(next.balances.rewards_funded, installment.reward_amount)?;
        next.finish()
    }

    /// Reallocate pool cash to payout funding and record an equal receivable.
    ///
    /// The caller must determine the permitted coverage amount and record its
    /// unique installment. This neither collects an unpaid service fee nor
    /// creates member-paid refund credit.
    pub fn advance_to_payout(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }

        let mut next = self.clone();
        next.balances.pool_cash = subtract(next.balances.pool_cash, amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, amount)?;
        next.balances.advance_receivable = add(next.balances.advance_receivable, amount)?;
        next.finish()
    }

    /// Fund a payout subsidy from pool cash without creating member debt.
    /// This never creates member-paid refund credit or a separate reward payment.
    pub fn apply_reward(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }

        let mut next = self.clone();
        next.balances.pool_cash = subtract(next.balances.pool_cash, amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, amount)?;
        next.balances.rewards_funded = add(next.balances.rewards_funded, amount)?;
        next.finish()
    }

    /// Record a scheduled service fee still owed, without fabricating cash.
    /// The caller must prevent recording the same fee more than once.
    pub fn record_unpaid_fee(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        let mut next = self.clone();
        next.balances.unpaid_fee_receivable = add(next.balances.unpaid_fee_receivable, amount)?;
        next.finish()
    }

    /// Receive actual advance-recovery cash into the pool.
    /// The existing payout funding remains unchanged, avoiding double funding.
    pub fn recover_advance(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.advance_receivable {
            return Err(Error::InsufficientReceivable);
        }

        let mut next = self.clone();
        next.balances.controlled_cash = add(next.balances.controlled_cash, amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, amount)?;
        next.balances.advance_receivable = subtract(next.balances.advance_receivable, amount)?;
        next.finish()
    }

    /// Receive an already-recorded service fee as actual pool cash.
    /// Fee collection is counted once, at receipt rather than at coverage.
    pub fn collect_fee_receivable(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.unpaid_fee_receivable {
            return Err(Error::InsufficientReceivable);
        }

        let mut next = self.clone();
        next.balances.controlled_cash = add(next.balances.controlled_cash, amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, amount)?;
        next.balances.unpaid_fee_receivable =
            subtract(next.balances.unpaid_fee_receivable, amount)?;
        next.balances.fees_collected = add(next.balances.fees_collected, amount)?;
        next.finish()
    }

    /// Reclassify real pool cash for a vacancy or replaced slot, without debt.
    pub(crate) fn move_pool_to_payout(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }
        let mut next = self.clone();
        next.balances.pool_cash = subtract(next.balances.pool_cash, amount)?;
        next.balances.payout_cash = add(next.balances.payout_cash, amount)?;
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
    pub(crate) fn recover_pool_payout(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.payout_cash {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.payout_cash = subtract(next.balances.payout_cash, amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, amount)?;
        next.finish()
    }
    pub(crate) fn forgo_fee_receivable(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        if amount < 0 || amount > self.balances.unpaid_fee_receivable {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.unpaid_fee_receivable =
            subtract(next.balances.unpaid_fee_receivable, amount)?;
        next.finish()
    }
    pub(crate) fn reclassify_advance_as_replacement(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        if amount < 0 || amount > self.balances.advance_receivable {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.advance_receivable = subtract(next.balances.advance_receivable, amount)?;
        next.finish()
    }
    pub(crate) fn reserve_default_refund(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.pool_cash {
            return Err(Error::InsufficientPool);
        }
        let mut next = self.clone();
        next.balances.pool_cash = subtract(next.balances.pool_cash, amount)?;
        next.balances.refund_reserved_cash = add(next.balances.refund_reserved_cash, amount)?;
        next.finish()
    }
    pub(crate) fn release_default_refund(&self, amount: i128) -> Result<Self, Error> {
        self.reconcile()?;
        positive(amount)?;
        if amount > self.balances.refund_reserved_cash {
            return Err(Error::AccountingInvariant);
        }
        let mut next = self.clone();
        next.balances.refund_reserved_cash = subtract(next.balances.refund_reserved_cash, amount)?;
        next.balances.pool_cash = add(next.balances.pool_cash, amount)?;
        next.finish()
    }
    fn finish(self) -> Result<Self, Error> {
        self.reconcile()?;
        Ok(self)
    }
}

fn validate_installment(installment: &Installment) -> Result<(), Error> {
    if installment.period == 0 {
        return Err(Error::InvalidPeriod);
    }
    if [
        installment.base_amount,
        installment.fee_amount,
        installment.reward_amount,
        installment.member_amount,
    ]
    .iter()
    .any(|amount| *amount < 0)
    {
        return Err(Error::InvalidAmount);
    }
    if installment.base_amount == 0
        || installment.base_amount <= installment.reward_amount
        || (installment.fee_amount > 0 && installment.reward_amount > 0)
    {
        return Err(Error::AccountingInvariant);
    }
    let incoming = add(installment.member_amount, installment.reward_amount)?;
    let allocated = add(installment.base_amount, installment.fee_amount)?;
    if incoming != allocated {
        return Err(Error::AccountingInvariant);
    }
    Ok(())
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
