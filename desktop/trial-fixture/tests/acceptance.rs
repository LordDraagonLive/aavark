use aarvak_trial_fixture::within_limit;

#[test]
fn accepts_values_below_the_limit() {
    assert!(within_limit(63));
}

#[test]
fn accepts_the_inclusive_limit() {
    assert!(within_limit(64));
}

#[test]
fn rejects_values_above_the_limit() {
    assert!(!within_limit(65));
}
