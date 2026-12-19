use crate::job::{DispatchError, Job, JobStatus};

#[test]
fn initialised_correctly() {
    let socks = "socks";
    let amazon = "Amazon".to_string();
    let actual = Job::new(socks, amazon.clone(), None);

    assert_eq!(*actual.payload(), socks);
    assert_eq!(actual.source(), amazon);
    assert_eq!(actual.attempts(), 0);
    assert_eq!(actual.max_attempts(), None);
    assert_eq!(actual.is_delivered(), false);
}

#[test]
fn mark_delivered() {
    let mut boots = Job::new("boots", "Amazon".to_string(), Some(1));
    let _ = boots.mark_delivered();
    assert_eq!(boots.max_attempts(), Some(1));
    assert_eq!(boots.is_delivered(), true);
}

#[test]
fn cannot_mark_delivered_twice() {
    let mut boots = Job::new("boots", "Amazon".to_string(), None);
    boots.mark_delivered().unwrap();

    assert_eq!(
        boots.mark_delivered().unwrap_err(),
        DispatchError::AlreadyDelivered
    );
}

#[test]
fn record_delivery_attempt_until_exhausted() {
    let mut pen = Job::new("pen", "Amazon".to_string(), Some(2));
    pen.record_delivery_attempt().unwrap();
    pen.record_delivery_attempt().unwrap();
    assert_eq!(pen.record_delivery_attempt().unwrap_err(), DispatchError::RetriesExhausted);
    assert_eq!(pen.status(), JobStatus::Failed);
}

#[test]
fn can_retry_newly_created() {
    let pen = Job::new("pen", "Amazon".to_string(), Some(1));
    assert!(pen.can_retry())
}

#[test]
fn cant_retry_delivered() {
    let mut pen = Job::new("pen", "Amazon".to_string(), Some(1));
    pen.mark_delivered().unwrap();
    assert!(!pen.can_retry());
}

#[test]
fn cant_retry_when_exhausted() {
    let mut pen = Job::new("pen", "Amazon".to_string(), Some(1));
    pen.record_delivery_attempt().unwrap();
    assert!(!pen.can_retry());
}

#[test]
fn can_retry_when_no_limit_set() {
    let mut pen = Job::new("pen", "Amazon".to_string(), None);
    pen.record_delivery_attempt().unwrap();
    assert!(pen.can_retry());
    pen.record_delivery_attempt().unwrap();
    assert!(pen.can_retry());
}

#[test]
fn fail_undelivered(){
    let mut pen = Job::new("pen", "Amazon".to_string(), None);
    pen.fail();
    assert_eq!(pen.status(), JobStatus::Failed);
}

#[test]
fn cannot_fail_delivered(){
    let mut pen = Job::new("pen", "Amazon".to_string(), None);
    pen.mark_delivered().unwrap();
    pen.fail();
    assert_eq!(pen.status(), JobStatus::Delivered);
}