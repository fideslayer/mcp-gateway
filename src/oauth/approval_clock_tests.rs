#[cfg(test)]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::approval_token::{epoch_secs, now_secs};

#[test]
fn a_clock_before_the_epoch_gives_no_time_instead_of_zero() {
    let clock_error = UNIX_EPOCH.duration_since(SystemTime::now() + Duration::from_secs(60));

    assert_eq!(epoch_secs(clock_error), None);
}

#[test]
fn a_readable_clock_gives_whole_seconds() {
    assert_eq!(epoch_secs(Ok(Duration::from_millis(5_900))), Some(5));
    assert!(now_secs().is_some_and(|now| now > 1_700_000_000));
}
