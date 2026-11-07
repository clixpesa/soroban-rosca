//! Typed consumer facade for the compact public boundary.
use crate::*;
use soroban_sdk::{ConversionError, IntoVal, InvokeError, Symbol, Val};
#[cfg(test)]
macro_rules! begin {
    ($client:expr) => {
        (!$client.env.in_contract()).then(|| {
            $client
                .env
                .cost_estimate()
                .budget()
                .reset_limits(400_000_000, 41_943_040);
            $client
                .env
                .host()
                .set_shadow_budget_limits(1_000_000_000, 1_000_000_000)
                .unwrap();
            $client.env.host().snapshot_auth_manager().unwrap()
        })
    };
}
pub struct Client<'a> {
    pub env: &'a Env,
    pub address: &'a Address,
}
impl<'a> Client<'a> {
    // Match SDK-generated clients' per-invocation authorization isolation.
    // Only diagnostic shadow work uses the larger budget; actual execution
    // retains the observed Testnet CPU and memory limits.
    pub fn new(env: &'a Env, address: &'a Address) -> Self {
        Self { env, address }
    }
    pub fn extend_group(&self, deadline: &u64, index: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendGroup(deadline.clone(), index.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_group(
        &self,
        deadline: &u64,
        index: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendGroup(deadline.clone(), index.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_circle_index(&self, index: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendCircleIndex(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_circle_index(
        &self,
        index: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendCircleIndex(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_payout(&self, circle_id: &BytesN<32>, period: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendPayout(circle_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_payout(
        &self,
        circle_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendPayout(circle_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_default(&self, enrollment_id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefault(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_default(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefault(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_default_index(&self, index: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefaultIndex(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_default_index(
        &self,
        index: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefaultIndex(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_loan(&self, enrollment_id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendLoan(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_loan(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendLoan(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_interest(&self, enrollment_id: &BytesN<32>, period: &u64) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendInterest(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_interest(
        &self,
        enrollment_id: &BytesN<32>,
        period: &u64,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendInterest(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_loan_repayment(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendLoanRepayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_loan_repayment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendLoanRepayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn funding_status(&self, deadline: &u64) -> GroupFundingStatus {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::FundingStatus(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_funding_status(
        &self,
        deadline: &u64,
    ) -> Result<Result<GroupFundingStatus, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::FundingStatus(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn refund_batch(&self, key: &RefundBatchKey) -> RefundBatch {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundBatch(key.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_refund_batch(
        &self,
        key: &RefundBatchKey,
    ) -> Result<Result<RefundBatch, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundBatch(key.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn refund_assignment(&self, enrollment_id: &BytesN<32>) -> RefundAssignment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundAssignment(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_refund_assignment(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<RefundAssignment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundAssignment(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn default_refund_receipt(&self, enrollment_id: &BytesN<32>) -> DefaultRefundReceipt {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultRefundReceipt(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_default_refund_receipt(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<DefaultRefundReceipt, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultRefundReceipt(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn refund_batch_item(&self, key: &RefundBatchKey, index: &u32) -> BytesN<32> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundBatchItem(key.clone(), index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_refund_batch_item(
        &self,
        key: &RefundBatchKey,
        index: &u32,
    ) -> Result<Result<BytesN<32>, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::RefundBatchItem(key.clone(), index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn discover_refunds(&self, deadline: &u64, limit: &u32) -> RefundBatch {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_refunds"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_discover_refunds(
        &self,
        deadline: &u64,
        limit: &u32,
    ) -> Result<Result<RefundBatch, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_refunds"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn discover_refund_only(&self, id: &BytesN<32>, limit: &u32) -> RefundBatch {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_refund_only"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), limit.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_discover_refund_only(
        &self,
        id: &BytesN<32>,
        limit: &u32,
    ) -> Result<Result<RefundBatch, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_refund_only"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), limit.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn fund_refunds(&self, key: &RefundBatchKey) -> RefundBatch {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "fund_refunds"),
            soroban_sdk::vec!(self.env, key.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_fund_refunds(
        &self,
        key: &RefundBatchKey,
    ) -> Result<Result<RefundBatch, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "fund_refunds"),
            soroban_sdk::vec!(self.env, key.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn settle_default_refund(&self, key: &RefundBatchKey, index: &u32) -> DefaultRefundReceipt {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "settle_default_refund"),
            soroban_sdk::vec!(self.env, key.into_val(self.env), index.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_settle_default_refund(
        &self,
        key: &RefundBatchKey,
        index: &u32,
    ) -> Result<Result<DefaultRefundReceipt, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "settle_default_refund"),
            soroban_sdk::vec!(self.env, key.into_val(self.env), index.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_refund_batch(&self, key: &RefundBatchKey) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendRefundBatch(key.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_refund_batch(
        &self,
        key: &RefundBatchKey,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendRefundBatch(key.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_default_refund(&self, key: &RefundBatchKey, index: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefaultRefund(key.clone(), index.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_default_refund(
        &self,
        key: &RefundBatchKey,
        index: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendDefaultRefund(key.clone(), index.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn process_loan(&self, enrollment_id: &BytesN<32>, limit: &u32) -> Loan {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_loan"),
            soroban_sdk::vec!(
                self.env,
                enrollment_id.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_process_loan(
        &self,
        enrollment_id: &BytesN<32>,
        limit: &u32,
    ) -> Result<Result<Loan, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_loan"),
            soroban_sdk::vec!(
                self.env,
                enrollment_id.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn loan(&self, enrollment_id: &BytesN<32>) -> Loan {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Loan(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_loan(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<Loan, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Loan(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn interest_charge(&self, enrollment_id: &BytesN<32>, period: &u64) -> InterestCharge {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::InterestCharge(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_interest_charge(
        &self,
        enrollment_id: &BytesN<32>,
        period: &u64,
    ) -> Result<Result<InterestCharge, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::InterestCharge(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn repay_loan(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        amount: &i128,
    ) -> LoanRepayment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "repay_loan"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_repay_loan(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        amount: &i128,
    ) -> Result<Result<LoanRepayment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "repay_loan"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn loan_repayment(&self, id: &BytesN<32>) -> LoanRepayment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::LoanRepayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_loan_repayment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<LoanRepayment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::LoanRepayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn process_default(&self, enrollment_id: &BytesN<32>) -> DefaultRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_default"),
            soroban_sdk::vec!(self.env, enrollment_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_process_default(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<DefaultRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_default"),
            soroban_sdk::vec!(self.env, enrollment_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn default_record(&self, enrollment_id: &BytesN<32>) -> DefaultRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultRecord(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_default_record(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<DefaultRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultRecord(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn default_count(&self) -> u32 {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::DefaultCount).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_default_count(
        &self,
    ) -> Result<Result<u32, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::DefaultCount).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn default_at(&self, index: &u32) -> BytesN<32> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultAt(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_default_at(
        &self,
        index: &u32,
    ) -> Result<Result<BytesN<32>, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DefaultAt(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn execute_payout(&self, circle_id: &BytesN<32>, period: &u32) -> PayoutSettlement {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "execute_payout"),
            soroban_sdk::vec!(
                self.env,
                circle_id.into_val(self.env),
                period.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_execute_payout(
        &self,
        circle_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<PayoutSettlement, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "execute_payout"),
            soroban_sdk::vec!(
                self.env,
                circle_id.into_val(self.env),
                period.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn payout(&self, circle_id: &BytesN<32>, period: &u32) -> PayoutSettlement {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Payout(circle_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_payout(
        &self,
        circle_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<PayoutSettlement, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Payout(circle_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle_count(&self) -> u32 {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::CircleCount).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle_count(
        &self,
    ) -> Result<Result<u32, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::CircleCount).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle_at(&self, index: &u32) -> BytesN<32> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleAt(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle_at(
        &self,
        index: &u32,
    ) -> Result<Result<BytesN<32>, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleAt(index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn due_count(&self, deadline: &u64) -> u32 {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DueCount(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_due_count(
        &self,
        deadline: &u64,
    ) -> Result<Result<u32, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DueCount(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn due_circle(&self, deadline: &u64, index: &u32) -> DueCircle {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DueCircle(deadline.clone(), index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_due_circle(
        &self,
        deadline: &u64,
        index: &u32,
    ) -> Result<Result<DueCircle, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::DueCircle(deadline.clone(), index.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn funding_group(&self, deadline: &u64) -> FundingGroup {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::FundingGroup(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_funding_group(
        &self,
        deadline: &u64,
    ) -> Result<Result<FundingGroup, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::FundingGroup(deadline.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle_funding(&self, circle_id: &BytesN<32>, period: &u32) -> CircleFunding {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleFunding(circle_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle_funding(
        &self,
        circle_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<CircleFunding, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleFunding(circle_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn discover_group(&self, deadline: &u64, limit: &u32) -> FundingGroup {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_group"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_discover_group(
        &self,
        deadline: &u64,
        limit: &u32,
    ) -> Result<Result<FundingGroup, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "discover_group"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                limit.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn fund_group_circle(&self, deadline: &u64, index: &u32) -> FundingGroup {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "fund_group_circle"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                index.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_fund_group_circle(
        &self,
        deadline: &u64,
        index: &u32,
    ) -> Result<Result<FundingGroup, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "fund_group_circle"),
            soroban_sdk::vec!(
                self.env,
                deadline.into_val(self.env),
                index.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn loan_manager_address(&self) -> Address {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::LoanManagerAddress).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_loan_manager_address(
        &self,
    ) -> Result<Result<Address, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::LoanManagerAddress).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn operator(&self) -> Address {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Operator).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_operator(
        &self,
    ) -> Result<Result<Address, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Operator).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn roles(&self) -> RoleConfig {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Roles).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_roles(
        &self,
    ) -> Result<Result<RoleConfig, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Roles).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn replace_assessor(
        &self,
        expected_current: &Address,
        replacement: &Address,
    ) -> RoleConfig {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "replace_assessor"),
            soroban_sdk::vec!(
                self.env,
                expected_current.into_val(self.env),
                replacement.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_replace_assessor(
        &self,
        expected_current: &Address,
        replacement: &Address,
    ) -> Result<Result<RoleConfig, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "replace_assessor"),
            soroban_sdk::vec!(
                self.env,
                expected_current.into_val(self.env),
                replacement.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn replace_guardian(
        &self,
        expected_current: &Address,
        replacement: &Address,
    ) -> RoleConfig {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "replace_guardian"),
            soroban_sdk::vec!(
                self.env,
                expected_current.into_val(self.env),
                replacement.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_replace_guardian(
        &self,
        expected_current: &Address,
        replacement: &Address,
    ) -> Result<Result<RoleConfig, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "replace_guardian"),
            soroban_sdk::vec!(
                self.env,
                expected_current.into_val(self.env),
                replacement.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn propose_handover(&self, id: &BytesN<32>, incoming: &Address) -> AdministratorHandover {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "propose_handover"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), incoming.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_propose_handover(
        &self,
        id: &BytesN<32>,
        incoming: &Address,
    ) -> Result<Result<AdministratorHandover, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "propose_handover"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), incoming.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn cancel_handover(&self, id: &BytesN<32>) -> AdministratorHandover {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "cancel_handover"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_cancel_handover(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<AdministratorHandover, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "cancel_handover"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn accept_handover(
        &self,
        id: &BytesN<32>,
        expected_outgoing: &Address,
    ) -> AdministratorHandover {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "accept_handover"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                expected_outgoing.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_accept_handover(
        &self,
        id: &BytesN<32>,
        expected_outgoing: &Address,
    ) -> Result<Result<AdministratorHandover, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "accept_handover"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                expected_outgoing.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn handover(&self, id: &BytesN<32>) -> AdministratorHandover {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Handover(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_handover(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<AdministratorHandover, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Handover(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn pending_handover(&self) -> PendingHandover {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::PendingHandover).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_pending_handover(
        &self,
    ) -> Result<Result<PendingHandover, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::PendingHandover).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_handover(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendHandover(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_handover(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendHandover(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn enrollment_paused(&self) -> bool {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::EnrollmentPaused).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_enrollment_paused(
        &self,
    ) -> Result<Result<bool, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::EnrollmentPaused).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn pause_enrollment(&self) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "pause_enrollment"),
            soroban_sdk::Vec::<Val>::new(self.env),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_pause_enrollment(
        &self,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "pause_enrollment"),
            soroban_sdk::Vec::<Val>::new(self.env),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn resume_enrollment(&self) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "resume_enrollment"),
            soroban_sdk::Vec::<Val>::new(self.env),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_resume_enrollment(
        &self,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "resume_enrollment"),
            soroban_sdk::Vec::<Val>::new(self.env),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn submit_assessment(&self, request: &AssessmentRequest) -> AssessmentRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "submit_assessment"),
            soroban_sdk::vec!(self.env, request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_submit_assessment(
        &self,
        request: &AssessmentRequest,
    ) -> Result<Result<AssessmentRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "submit_assessment"),
            soroban_sdk::vec!(self.env, request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn assessment(&self, member: &Address) -> AssessmentRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Assessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_assessment(
        &self,
        member: &Address,
    ) -> Result<Result<AssessmentRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Assessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn eligible_assessment(&self, member: &Address) -> AssessmentRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::EligibleAssessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_eligible_assessment(
        &self,
        member: &Address,
    ) -> Result<Result<AssessmentRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::EligibleAssessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn revoke_assessment(
        &self,
        member: &Address,
        version: &u64,
        by: &Address,
    ) -> AssessmentRecord {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "revoke_assessment"),
            soroban_sdk::vec!(
                self.env,
                member.into_val(self.env),
                version.into_val(self.env),
                by.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_revoke_assessment(
        &self,
        member: &Address,
        version: &u64,
        by: &Address,
    ) -> Result<Result<AssessmentRecord, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "revoke_assessment"),
            soroban_sdk::vec!(
                self.env,
                member.into_val(self.env),
                version.into_val(self.env),
                by.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_assessment(&self, member: &Address) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendAssessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_assessment(
        &self,
        member: &Address,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendAssessment(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn join(&self, id: &BytesN<32>, request: &JoinRequest) -> Enrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "join"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_join(
        &self,
        id: &BytesN<32>,
        request: &JoinRequest,
    ) -> Result<Result<Enrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "join"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn enrollment(&self, id: &BytesN<32>) -> Enrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Enrollment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_enrollment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<Enrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Enrollment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn member_profile(&self, member: &Address) -> MemberProfile {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::MemberProfile(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_member_profile(
        &self,
        member: &Address,
    ) -> Result<Result<MemberProfile, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::MemberProfile(member.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle_enrollment(&self, circle_id: &BytesN<32>) -> CircleEnrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleEnrollment(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle_enrollment(
        &self,
        circle_id: &BytesN<32>,
    ) -> Result<Result<CircleEnrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleEnrollment(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn exit_enrollment(&self, id: &BytesN<32>) -> Enrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "exit_enrollment"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_exit_enrollment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<Enrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "exit_enrollment"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn cancel_underfilled(&self, circle_id: &BytesN<32>, by: &Address) -> CircleEnrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "cancel_underfilled"),
            soroban_sdk::vec!(
                self.env,
                circle_id.into_val(self.env),
                by.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_cancel_underfilled(
        &self,
        circle_id: &BytesN<32>,
        by: &Address,
    ) -> Result<Result<CircleEnrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "cancel_underfilled"),
            soroban_sdk::vec!(
                self.env,
                circle_id.into_val(self.env),
                by.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn activate_circle(&self, circle_id: &BytesN<32>) -> CircleActivation {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "activate_circle"),
            soroban_sdk::vec!(self.env, circle_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_activate_circle(
        &self,
        circle_id: &BytesN<32>,
    ) -> Result<Result<CircleActivation, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "activate_circle"),
            soroban_sdk::vec!(self.env, circle_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle_activation(&self, circle_id: &BytesN<32>) -> CircleActivation {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleActivation(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle_activation(
        &self,
        circle_id: &BytesN<32>,
    ) -> Result<Result<CircleActivation, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::CircleActivation(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_activation(&self, circle_id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendActivation(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_activation(
        &self,
        circle_id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendActivation(circle_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn claim_enrollment_refund(&self, id: &BytesN<32>) -> EnrollmentRefund {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "claim_enrollment_refund"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_claim_enrollment_refund(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<EnrollmentRefund, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "claim_enrollment_refund"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn enrollment_refund(&self, id: &BytesN<32>) -> EnrollmentRefund {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::EnrollmentRefund(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_enrollment_refund(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<EnrollmentRefund, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::EnrollmentRefund(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_enrollment_refund(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendEnrollmentRefund(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_enrollment_refund(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendEnrollmentRefund(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn pay_installment(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        period: &u32,
        amount: &i128,
    ) -> PaymentReceipt {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "pay_installment"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                period.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_pay_installment(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        period: &u32,
        amount: &i128,
    ) -> Result<Result<PaymentReceipt, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "pay_installment"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                period.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn payment_receipt(&self, id: &BytesN<32>) -> PaymentReceipt {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::PaymentReceipt(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_payment_receipt(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<PaymentReceipt, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::PaymentReceipt(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn obligation(&self, enrollment_id: &BytesN<32>, period: &u32) -> Obligation {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Obligation(enrollment_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_obligation(
        &self,
        enrollment_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<Obligation, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Obligation(enrollment_id.clone(), period.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_payment(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendPayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_payment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendPayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_obligation(&self, enrollment_id: &BytesN<32>, period: &u32) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendObligation(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_obligation(
        &self,
        enrollment_id: &BytesN<32>,
        period: &u32,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendObligation(enrollment_id.clone(), period.clone()))
                    .into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn pay_arrears(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        amount: &i128,
    ) -> ArrearsPayment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "pay_arrears"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_pay_arrears(
        &self,
        id: &BytesN<32>,
        enrollment_id: &BytesN<32>,
        amount: &i128,
    ) -> Result<Result<ArrearsPayment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "pay_arrears"),
            soroban_sdk::vec!(
                self.env,
                id.into_val(self.env),
                enrollment_id.into_val(self.env),
                amount.into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn arrears_payment(&self, id: &BytesN<32>) -> ArrearsPayment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::ArrearsPayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_arrears_payment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<ArrearsPayment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::ArrearsPayment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn process_arrears(&self, enrollment_id: &BytesN<32>) -> ArrearsState {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_arrears"),
            soroban_sdk::vec!(self.env, enrollment_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_process_arrears(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<ArrearsState, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "process_arrears"),
            soroban_sdk::vec!(self.env, enrollment_id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn arrears(&self, enrollment_id: &BytesN<32>) -> ArrearsState {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Arrears(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_arrears(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<ArrearsState, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Arrears(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_arrears(&self, enrollment_id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendArrears(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_arrears(
        &self,
        enrollment_id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendArrears(enrollment_id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn complete_enrollment(&self, id: &BytesN<32>) -> Enrollment {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "complete_enrollment"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_complete_enrollment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<Enrollment, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "complete_enrollment"),
            soroban_sdk::vec!(self.env, id.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_enrollment(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendEnrollment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_enrollment(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendEnrollment(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn asset(&self) -> AssetConfig {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Asset).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_asset(
        &self,
    ) -> Result<Result<AssetConfig, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Asset).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn accounting(&self) -> AccountingSnapshot {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Accounting).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_accounting(
        &self,
    ) -> Result<Result<AccountingSnapshot, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Accounting).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn custody(&self) -> CustodyStatus {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Custody).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_custody(
        &self,
    ) -> Result<Result<CustodyStatus, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(self.env, (ReadRequest::Custody).into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn top_up(&self, id: &BytesN<32>, amount: &i128) -> ReserveTopUp {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "top_up"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), amount.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_top_up(
        &self,
        id: &BytesN<32>,
        amount: &i128,
    ) -> Result<Result<ReserveTopUp, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "top_up"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), amount.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn top_up_receipt(&self, id: &BytesN<32>) -> ReserveTopUp {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::TopUpReceipt(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_top_up_receipt(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<ReserveTopUp, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::TopUpReceipt(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_top_up(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendTopUp(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_top_up(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendTopUp(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn create_circle(&self, id: &BytesN<32>, request: &CircleRequest) -> Circle {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "create_circle"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_create_circle(
        &self,
        id: &BytesN<32>,
        request: &CircleRequest,
    ) -> Result<Result<Circle, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "create_circle"),
            soroban_sdk::vec!(self.env, id.into_val(self.env), request.into_val(self.env)),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn circle(&self, id: &BytesN<32>) -> Circle {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Circle(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_circle(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<Circle, ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "read"),
            soroban_sdk::vec!(
                self.env,
                (ReadRequest::Circle(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn extend_circle(&self, id: &BytesN<32>) -> () {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendCircle(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }
    pub fn try_extend_circle(
        &self,
        id: &BytesN<32>,
    ) -> Result<Result<(), ConversionError>, Result<Error, InvokeError>> {
        #[cfg(test)]
        let previous_auth = begin!(self);
        let result = self.env.try_invoke_contract(
            self.address,
            &Symbol::new(self.env, "maintain"),
            soroban_sdk::vec!(
                self.env,
                (MaintenanceRequest::ExtendCircle(id.clone())).into_val(self.env)
            ),
        );
        #[cfg(test)]
        if let Some(auth) = previous_auth {
            self.env.host().set_auth_manager(auth).unwrap();
        }
        result
    }

    pub fn contribute(&self, enrollment_id: &BytesN<32>, period: &u32) -> PaymentReceipt {
        use soroban_sdk::xdr::ToXdr;
        let payload = (
            Symbol::new(self.env, "full_installment"),
            enrollment_id.clone(),
            *period,
        )
            .to_xdr(self.env);
        let id = self.env.crypto().sha256(&payload).to_bytes();
        let amount = self
            .try_payment_receipt(&id)
            .ok()
            .and_then(Result::ok)
            .map_or_else(
                || self.obligation(enrollment_id, period).remaining().unwrap(),
                |r| r.amount,
            );
        self.pay_installment(&id, enrollment_id, period, &amount)
    }
}
