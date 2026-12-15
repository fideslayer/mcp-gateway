mod caller_bearer_policy;
#[cfg(test)]
#[path = "unscoped_read_only_fixture_tests.rs"]
pub(crate) mod unscoped_read_only_fixture;

pub(crate) use caller_bearer_policy::caller_bearer_policy;
