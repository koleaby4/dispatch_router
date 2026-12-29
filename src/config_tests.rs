use crate::config;

#[test]
fn config_initialised_ok_with_max_attempts() {
    let args = vec![
        String::from("jobs.rs"),
        String::from("Pencil"),
        String::from("Amazon"),
        String::from("42"),
    ];
    let cfg = config::Config::new(&args).unwrap();
    assert_eq!(cfg.payload, "Pencil");
    assert_eq!(cfg.source, "Amazon");
    assert_eq!(cfg.max_attempts, Some(42));
}

#[test]
fn config_initialised_ok_without_max_attempts() {
    let args = vec![
        String::from("jobs.rs"),
        String::from("Pencil"),
        String::from("Amazon"),
    ];
    let cfg = config::Config::new(&args).unwrap();
    assert_eq!(cfg.payload, "Pencil");
    assert_eq!(cfg.source, "Amazon");
    assert_eq!(cfg.max_attempts, None);
}

#[test]
fn config_initialisation_errors_on_few_args() {
    let args = vec![String::from("jobs.rs"), String::from("Cap")];
    let err = config::Config::new(&args).err().unwrap();
    assert!(err.contains("expected the following arguments: payload, source and max_attempts."));
}

#[test]
fn config_initialisation_errors_on_many_args() {
    let args = vec![
        String::from("jobs.rs"),
        String::from("Cap"),
        String::from("Amazon"),
        String::from("13"),
        String::from("unexpected arg"),
    ];
    let err = config::Config::new(&args).err().unwrap();
    assert!(err.contains("expected the following arguments: payload, source and max_attempts."));
}

#[test]
fn config_initialisation_errors_max_attempts_too_large() {
    let args = vec![
        String::from("jobs.rs"),
        String::from("Cap"),
        String::from("Amazon"),
        String::from("256"),
    ];
    let err = config::Config::new(&args).err().unwrap();
    assert_eq!(err, "error parsing max_attempts=`256`");
}
