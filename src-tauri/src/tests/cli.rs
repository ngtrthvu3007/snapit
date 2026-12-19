use crate::wants_capture;

#[test]
fn capture_flag_detected() {
    assert!(wants_capture(&["snapit".into(), "--capture".into()]));
    assert!(!wants_capture(&["snapit".into()]));
}
