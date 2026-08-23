use super::tool;

#[test]
fn list_workspaces_tool_declares_an_object_input_schema() {
    let tool = tool::tool();

    assert_eq!(tool.input_schema["type"], "object");
}
