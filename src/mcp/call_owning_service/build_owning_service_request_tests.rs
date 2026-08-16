#[test]
fn missing_path_parameter_names_the_first_unsubstituted_parameter() {
    assert_eq!(
        super::build_owning_service_request::missing_path_parameter(
            "/api/v1/systems/{system_id}/members/{user_id}",
        ),
        Some("system_id")
    );
}
