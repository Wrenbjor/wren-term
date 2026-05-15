use std::sync::{Arc, Mutex};
use crate::llm::client::LlmClient;
use crate::llm::LlmMessage;

pub struct Agent {
    llm_client: LlmClient,
    pending_plan: Arc<Mutex<Option<Plan>>>,
    is_waiting_for_approval: Arc<Mutex<bool>>,
    execution_state: Arc<Mutex<ExecutionState>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub description: String,
    pub steps: Vec<PlanStep>,
    pub command: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlanStep {
    pub index: usize,
    pub command: String,
    pub description: String,
    pub requires_approval: bool,
}

#[derive(Debug, Clone)]
pub enum ExecutionState {
    Idle,
    Planning,
    WaitingForApproval,
    Executing,
    Complete,
    Error(String),
}

impl Agent {
    pub fn new(llm_client: LlmClient) -> Self {
        Self {
            llm_client,
            pending_plan: Arc::new(Mutex::new(None)),
            is_waiting_for_approval: Arc::new(Mutex::new(false)),
            execution_state: Arc::new(Mutex::new(ExecutionState::Idle)),
        }
    }

    pub async fn generate_plan(&self, prompt: &str) -> Result<Plan, String> {
        {
            let mut state = self.execution_state.lock().unwrap();
            *state = ExecutionState::Planning;
        }

        let messages = vec![
            LlmMessage {
                role: "system".to_string(),
                content: "You are a terminal agent. You help users execute commands in their terminal. Generate a clear plan with step-by-step commands. Format your response as JSON with fields: description, steps (array of objects with index, command, description, requires_approval)."
                    .to_string(),
            },
            LlmMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ];

        let response = self.llm_client.chat(&messages, "gpt-4").await?;

        // Parse the JSON response (simplified)
        let plan: Plan = serde_json::from_str(&response.content).unwrap_or(Plan {
            description: response.content.clone(),
            steps: vec![PlanStep {
                index: 1,
                command: response.content.clone(),
                description: response.content.clone(),
                requires_approval: true,
            }],
            command: response.content,
        });

        {
            let mut pending = self.pending_plan.lock().unwrap();
            *pending = Some(plan.clone());
            let mut state = self.execution_state.lock().unwrap();
            *state = ExecutionState::WaitingForApproval;
        }

        {
            let mut waiting = self.is_waiting_for_approval.lock().unwrap();
            *waiting = true;
        }

        Ok(plan)
    }

    pub fn approve(&self) {
        {
            let mut waiting = self.is_waiting_for_approval.lock().unwrap();
            *waiting = false;
        }
        {
            let mut state = self.execution_state.lock().unwrap();
            *state = ExecutionState::Executing;
        }

        // Start executing the plan
        let pending = self.pending_plan.lock().unwrap().clone();
        if let Some(plan) = pending {
            let plan = plan;
            let execution_state = self.execution_state.clone();

            tokio::spawn(async move {
                for step in plan.steps {
                    let _ = Self::execute_step(&step).await;
                }
                let mut state = execution_state.lock().unwrap();
                *state = ExecutionState::Complete;
            });
        }
    }

    pub fn reject(&self) {
        {
            let mut waiting = self.is_waiting_for_approval.lock().unwrap();
            *waiting = false;
        }
        let mut state = self.execution_state.lock().unwrap();
        *state = ExecutionState::Idle;
    }

    pub fn edit_plan(&self) {
        let mut state = self.execution_state.lock().unwrap();
        *state = ExecutionState::WaitingForApproval;
    }

    pub fn is_waiting_for_approval(&self) -> bool {
        *self.is_waiting_for_approval.lock().unwrap()
    }

    pub fn get_pending_steps(&self) -> Vec<PlanStep> {
        self.pending_plan.lock().unwrap()
            .as_ref()
            .map(|p| p.steps.clone())
            .unwrap_or_default()
    }

    pub async fn execute_step(step: &PlanStep) -> Result<String, String> {
        let prompt = format!(
            "Execute this command: {}\nDescription: {}",
            step.command, step.description
        );

        let messages = vec![LlmMessage {
            role: "user".to_string(),
            content: prompt,
        }];

        let response = LlmClient::default().chat(&messages, "gpt-4").await?;
        Ok(response.content)
    }

    pub fn get_execution_state(&self) -> ExecutionState {
        self.execution_state.lock().unwrap().clone()
    }
}
