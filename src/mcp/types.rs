use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FlowInput {
    /// FidesLayer flow identifier.
    pub flow_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RunInput {
    /// FidesLayer run identifier.
    pub run_id: String,
}
