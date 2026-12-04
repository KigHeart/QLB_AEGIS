//! Bounded, provider-independent specialist agent execution.

#![forbid(unsafe_code)]

use aegis_types::{AgentId, AgentRole, TaskId};

/// Immutable contract defining one specialist's assignment and tool boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentContract {
    /// Stable worker identity.
    pub agent_id: AgentId,
    /// Specialist discipline.
    pub role: AgentRole,
    /// Task assigned to this worker.
    pub task_id: TaskId,
    /// Concrete objective; model output cannot expand this scope.
    pub objective: String,
    /// Conditions that the resulting work must satisfy.
    pub acceptance_criteria: Vec<String>,
    /// Exact tool names the worker may request.
    pub allowed_tools: Vec<String>,
}

/// Hard limits for one agent run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunLimits {
    /// Maximum model round trips.
    pub max_turns: usize,
    /// Maximum individual tool invocations.
    pub max_tool_calls: usize,
}

impl RunLimits {
    /// Reject zero limits so every run has an explicit, finite budget.
    pub fn validate(self) -> Result<Self, AgentError> {
        if self.max_turns == 0 || self.max_tool_calls == 0 {
            return Err(AgentError::InvalidLimits);
        }
        Ok(self)
    }
}

/// A message passed to or returned from the model provider.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentMessage {
    /// Message speaker.
    pub role: MessageRole,
    /// Plain-text content or an opaque tool payload.
    pub content: String,
}

/// Message speaker.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageRole {
    /// System-level task framing.
    System,
    /// User or orchestrator instruction.
    User,
    /// Model response.
    Assistant,
    /// Result returned by the controlled tool gateway.
    Tool,
}

/// Request sent to a model provider.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelRequest {
    /// Specialist contract.
    pub contract: AgentContract,
    /// Conversation history.
    pub messages: Vec<AgentMessage>,
}

/// A model-requested tool operation. All fields are untrusted model output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCall {
    /// Provider-generated call identifier.
    pub call_id: String,
    /// Registered tool name.
    pub tool_name: String,
    /// Opaque argument payload; the gateway must validate its schema.
    pub arguments: String,
}

/// Provider response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelResponse {
    /// The model has completed its turn without requesting tools.
    Final {
        /// Final response content.
        content: String,
    },
    /// The model requests one or more controlled tool operations.
    ToolCalls {
        /// Requested operations; each is checked against the contract and gateway.
        calls: Vec<ToolCall>,
    },
}

/// Provider failure. Implementations should avoid embedding secrets in details.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderError {
    /// Safe diagnostic description.
    pub detail: String,
}

/// Provider-neutral model interface. Adapters own network and credential handling.
pub trait ModelProvider {
    /// Produce one bounded response for the supplied request.
    fn complete(&mut self, request: &ModelRequest) -> Result<ModelResponse, ProviderError>;
}

/// A tool result returned after gateway validation and execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolResult {
    /// Original call identifier.
    pub call_id: String,
    /// Tool output, treated as untrusted data by the agent.
    pub output: String,
}

/// Errors returned by a controlled tool gateway.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolError {
    /// Safe diagnostic description.
    pub detail: String,
}

/// Mandatory boundary between model output and real-world operations.
///
/// Implementations must authenticate the worker identity, verify a task-scoped
/// permit through the authority kernel, validate arguments, enforce resource
/// scope, and record the action before performing it. A role prompt is not a
/// security control.
pub trait ToolGateway {
    /// Authorise and execute exactly one requested operation.
    fn execute(
        &mut self,
        agent_id: &AgentId,
        task_id: &TaskId,
        call: &ToolCall,
    ) -> Result<ToolResult, ToolError>;
}

/// Result of a completed run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentRun {
    /// Final model-authored response.
    pub final_output: String,
    /// Number of model round trips consumed.
    pub turns: usize,
    /// Number of tool operations executed.
    pub tool_calls: usize,
    /// Full interaction transcript for later evidence capture.
    pub transcript: Vec<AgentMessage>,
}

/// Runtime failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentError {
    /// A run limit was zero.
    InvalidLimits,
    /// The model provider failed.
    Provider(ProviderError),
    /// The model requested a tool outside the specialist contract.
    ToolNotAllowed(String),
    /// The model returned an empty tool-call batch.
    EmptyToolBatch,
    /// The tool-call budget was exhausted.
    ToolBudgetExceeded,
    /// The model did not complete before the turn budget was exhausted.
    TurnBudgetExceeded,
    /// The controlled gateway rejected or failed an operation.
    Tool(ToolError),
}

/// Execute one specialist assignment with finite budgets and no ambient tools.
pub fn run_agent<P, G>(
    provider: &mut P,
    gateway: &mut G,
    contract: AgentContract,
    initial_messages: Vec<AgentMessage>,
    limits: RunLimits,
) -> Result<AgentRun, AgentError>
where
    P: ModelProvider,
    G: ToolGateway,
{
    let limits = limits.validate()?;
    let mut transcript = initial_messages;
    let mut turns = 0;
    let mut tool_calls = 0;

    loop {
        if turns >= limits.max_turns {
            return Err(AgentError::TurnBudgetExceeded);
        }

        let request = ModelRequest {
            contract: contract.clone(),
            messages: transcript.clone(),
        };
        let response = provider.complete(&request).map_err(AgentError::Provider)?;
        turns += 1;

        match response {
            ModelResponse::Final { content } => {
                transcript.push(AgentMessage {
                    role: MessageRole::Assistant,
                    content: content.clone(),
                });
                return Ok(AgentRun {
                    final_output: content,
                    turns,
                    tool_calls,
                    transcript,
                });
            }
            ModelResponse::ToolCalls { calls } => {
                if calls.is_empty() {
                    return Err(AgentError::EmptyToolBatch);
                }

                if calls.len() > limits.max_tool_calls - tool_calls {
                    return Err(AgentError::ToolBudgetExceeded);
                }
                for call in &calls {
                    if !contract
                        .allowed_tools
                        .iter()
                        .any(|name| name == &call.tool_name)
                    {
                        return Err(AgentError::ToolNotAllowed(call.tool_name.clone()));
                    }
                }

                for call in calls {
                    let result = gateway
                        .execute(&contract.agent_id, &contract.task_id, &call)
                        .map_err(AgentError::Tool)?;
                    tool_calls += 1;
                    transcript.push(AgentMessage {
                        role: MessageRole::Tool,
                        content: format!("{}: {}", result.call_id, result.output),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use aegis_types::{AgentId, AgentRole, TaskId};

    use super::{
        AgentContract, AgentError, ModelProvider, ModelRequest, ModelResponse, ProviderError,
        RunLimits, ToolCall, ToolError, ToolGateway, ToolResult, run_agent,
    };

    struct ScriptedModel(VecDeque<Result<ModelResponse, ProviderError>>);

    impl ModelProvider for ScriptedModel {
        fn complete(&mut self, _request: &ModelRequest) -> Result<ModelResponse, ProviderError> {
            self.0.pop_front().expect("script contains a response")
        }
    }

    #[derive(Default)]
    struct CountingGateway(usize);

    impl ToolGateway for CountingGateway {
        fn execute(
            &mut self,
            _agent_id: &AgentId,
            _task_id: &TaskId,
            call: &ToolCall,
        ) -> Result<ToolResult, ToolError> {
            self.0 += 1;
            Ok(ToolResult {
                call_id: call.call_id.clone(),
                output: "checked".to_owned(),
            })
        }
    }

    fn contract() -> AgentContract {
        AgentContract {
            agent_id: AgentId("reviewer-1".to_owned()),
            role: AgentRole::AdversarialVerification,
            task_id: TaskId("task-1".to_owned()),
            objective: "Find protocol invariant violations".to_owned(),
            acceptance_criteria: vec!["Evidence-backed findings".to_owned()],
            allowed_tools: vec!["read_source".to_owned()],
        }
    }

    fn limits() -> RunLimits {
        RunLimits {
            max_turns: 3,
            max_tool_calls: 2,
        }
    }

    #[test]
    fn executes_only_allowlisted_tools_then_returns_final_output() {
        let mut model = ScriptedModel(VecDeque::from([
            Ok(ModelResponse::ToolCalls {
                calls: vec![ToolCall {
                    call_id: "call-1".to_owned(),
                    tool_name: "read_source".to_owned(),
                    arguments: "{}".to_owned(),
                }],
            }),
            Ok(ModelResponse::Final {
                content: "No invariant violation found in inspected files.".to_owned(),
            }),
        ]));
        let mut gateway = CountingGateway::default();

        let run = run_agent(&mut model, &mut gateway, contract(), Vec::new(), limits())
            .expect("bounded run succeeds");

        assert_eq!(run.turns, 2);
        assert_eq!(run.tool_calls, 1);
        assert_eq!(gateway.0, 1);
        assert!(run.final_output.contains("No invariant"));
    }

    #[test]
    fn rejects_tool_outside_contract_before_gateway_execution() {
        let mut model = ScriptedModel(VecDeque::from([Ok(ModelResponse::ToolCalls {
            calls: vec![ToolCall {
                call_id: "call-1".to_owned(),
                tool_name: "shell".to_owned(),
                arguments: "rm -rf /".to_owned(),
            }],
        })]));
        let mut gateway = CountingGateway::default();

        let result = run_agent(&mut model, &mut gateway, contract(), Vec::new(), limits());

        assert_eq!(result, Err(AgentError::ToolNotAllowed("shell".to_owned())));
        assert_eq!(gateway.0, 0);
    }

    #[test]
    fn tool_budget_is_enforced_before_the_next_execution() {
        let mut model = ScriptedModel(VecDeque::from([Ok(ModelResponse::ToolCalls {
            calls: vec![
                ToolCall {
                    call_id: "call-1".to_owned(),
                    tool_name: "read_source".to_owned(),
                    arguments: "{}".to_owned(),
                },
                ToolCall {
                    call_id: "call-2".to_owned(),
                    tool_name: "read_source".to_owned(),
                    arguments: "{}".to_owned(),
                },
                ToolCall {
                    call_id: "call-3".to_owned(),
                    tool_name: "read_source".to_owned(),
                    arguments: "{}".to_owned(),
                },
            ],
        })]));
        let mut gateway = CountingGateway::default();

        let result = run_agent(&mut model, &mut gateway, contract(), Vec::new(), limits());

        assert_eq!(result, Err(AgentError::ToolBudgetExceeded));
        assert_eq!(gateway.0, 0);
    }
}
