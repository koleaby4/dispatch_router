use crate::job::{DispatchError, Job};

#[test]
fn initialised_correctly() {
    let socks = "socks";
    let amazon = "Amazon".to_string();
    let actual = Job::new(socks, amazon.clone());

    assert_eq!(*actual.payload(), socks);
    assert_eq!(actual.source(), amazon);
    assert_eq!(actual.attempts(), 0);
    assert_eq!(actual.is_delivered(), false);
}

#[test]
fn mark_delivered() {
    let mut boots = Job::new("boots", "Amazon".to_string());
    boots.mark_delivered();
    assert_eq!(boots.is_delivered(), true);
}

#[test]
fn cannot_mark_delivered_twice() {
    let mut boots = Job::new("boots", "Amazon".to_string());
    boots.mark_delivered().unwrap();

    assert_eq!(
        boots.mark_delivered().unwrap_err(),
        DispatchError::AlreadyDelivered
    );
}
