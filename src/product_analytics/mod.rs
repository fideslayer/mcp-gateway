//! Server-side PostHog product events. Sends no tool arguments or results.

mod emit_tool_call_event;
mod tool_call_event;

pub(crate) use emit_tool_call_event::emit_tool_call_event;
pub(crate) use tool_call_event::{ToolCallEvent, ToolCallOutcome, reported_tool_name};

#[cfg(test)]
mod tool_call_event_tests;
