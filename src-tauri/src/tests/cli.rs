use crate::{CAPTURE_FLAG, CAPTURE_SCREEN_FLAG, has_flag};

#[test]
fn flags_detected_exactly() {
    let capture: Vec<String> = vec!["snapit".into(), "--capture".into()];
    let screen: Vec<String> = vec!["snapit".into(), "--capture-screen".into()];

    assert!(has_flag(&capture, CAPTURE_FLAG));
    assert!(!has_flag(&capture, CAPTURE_SCREEN_FLAG));
    assert!(has_flag(&screen, CAPTURE_SCREEN_FLAG));
    assert!(!has_flag(&screen, CAPTURE_FLAG));
    assert!(!has_flag(&["snapit".into()], CAPTURE_FLAG));
}
