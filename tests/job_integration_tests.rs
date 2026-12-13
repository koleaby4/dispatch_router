use dispatch_router::job::*;
#[test]
fn pass() {
    let mut eggs = Job::new("eggs", "Tesco".to_string());
    assert_eq!(
        eggs.is_delivered(),
        false,
        "newly created parcel should not be delivered"
    );

    assert_eq!(eggs.mark_delivered().is_err(), false, "first delivery should succeed");

    assert!(
        eggs.mark_delivered()
            .unwrap_err()
            .contains("already delivered")
    );
}
