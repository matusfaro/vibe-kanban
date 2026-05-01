use std::fmt;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use workspace_utils::approvals::{ApprovalStatus, QuestionStatus};

/// Errors emitted by executor approval services.
#[derive(Debug, Error)]
pub enum ExecutorApprovalError {
    #[error("executor approval session not registered")]
    SessionNotRegistered,
    #[error("executor approval request failed: {0}")]
    RequestFailed(String),
    #[error("executor approval service unavailable")]
    ServiceUnavailable,
    #[error("executor approval request cancelled")]
    Cancelled,
}

impl ExecutorApprovalError {
    pub fn request_failed<E: fmt::Display>(err: E) -> Self {
        Self::RequestFailed(err.to_string())
    }
}

/// Abstraction for executor approval backends.
#[async_trait]
pub trait ExecutorApprovalService: Send + Sync {
    /// Creates a tool approval request. Returns the approval_id immediately.
    ///
    /// `tool_input` is the payload the agent intends to pass to the tool
    /// (the `Bash` command, the `Edit` patch, an MCP call's argument object,
    /// …). It is opaque to the trait; backends may render a richer
    /// "is this OK?" prompt with it, or ignore it. Callers that don't have
    /// the input on hand pass `None`.
    async fn create_tool_approval(
        &self,
        tool_name: &str,
        tool_input: Option<&serde_json::Value>,
    ) -> Result<String, ExecutorApprovalError>;

    /// Creates a question approval request. Returns the approval_id immediately.
    async fn create_question_approval(
        &self,
        tool_name: &str,
        question_count: usize,
    ) -> Result<String, ExecutorApprovalError>;

    /// Waits for a tool approval to be resolved. Blocks until approved/denied/timed out.
    async fn wait_tool_approval(
        &self,
        approval_id: &str,
        cancel: CancellationToken,
    ) -> Result<ApprovalStatus, ExecutorApprovalError>;

    /// Waits for a question to be answered. Blocks until answered/timed out.
    async fn wait_question_answer(
        &self,
        approval_id: &str,
        cancel: CancellationToken,
    ) -> Result<QuestionStatus, ExecutorApprovalError>;
}

#[derive(Debug, Default)]
pub struct NoopExecutorApprovalService;

#[async_trait]
impl ExecutorApprovalService for NoopExecutorApprovalService {
    async fn create_tool_approval(
        &self,
        _tool_name: &str,
        _tool_input: Option<&serde_json::Value>,
    ) -> Result<String, ExecutorApprovalError> {
        Ok("noop".to_string())
    }

    async fn create_question_approval(
        &self,
        _tool_name: &str,
        _question_count: usize,
    ) -> Result<String, ExecutorApprovalError> {
        Ok("noop".to_string())
    }

    async fn wait_tool_approval(
        &self,
        _approval_id: &str,
        _cancel: CancellationToken,
    ) -> Result<ApprovalStatus, ExecutorApprovalError> {
        Ok(ApprovalStatus::Approved)
    }

    async fn wait_question_answer(
        &self,
        _approval_id: &str,
        _cancel: CancellationToken,
    ) -> Result<QuestionStatus, ExecutorApprovalError> {
        Err(ExecutorApprovalError::ServiceUnavailable)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolCallMetadata {
    pub tool_call_id: String,
}
