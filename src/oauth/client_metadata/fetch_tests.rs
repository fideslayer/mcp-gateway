use std::{future::pending, time::Duration};

use super::fetch::with_deadline;

#[tokio::test]
async fn deadline_returns_work_that_finishes_in_time() {
    assert_eq!(
        with_deadline(Duration::from_secs(5), async { 7 }).await,
        Some(7)
    );
}

#[tokio::test]
async fn deadline_cuts_off_work_that_never_finishes() {
    let result = with_deadline(Duration::from_millis(10), pending::<u8>()).await;
    assert_eq!(result, None);
}
