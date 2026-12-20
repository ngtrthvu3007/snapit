use std::time::Duration;

use crate::capture::{CaptureGuard, Shot, TIMEOUT_MESSAGE, require_monitors, within};

#[test]
fn guard_rejects_second_capture_until_end() {
    let guard = CaptureGuard::default();
    assert!(guard.try_begin());
    assert!(!guard.try_begin());
    guard.end();
    assert!(guard.try_begin());
}

#[test]
fn no_monitors_is_an_error() {
    // otherwise no overlay opens and the capture is never released
    assert!(require_monitors(Vec::new()).is_err());
    let one_monitor = vec![Shot {
        left: 0,
        top: 0,
        width: 1,
        height: 1,
        png: Vec::new(),
    }];
    assert_eq!(require_monitors(one_monitor).unwrap().len(), 1);
}

#[test]
fn stuck_capture_times_out() {
    let quick = within(Duration::from_secs(5), || Ok(1));
    assert_eq!(quick, Ok(1));

    let stuck = within(Duration::from_millis(50), || {
        std::thread::sleep(Duration::from_secs(2));
        Ok(())
    });
    assert_eq!(stuck, Err(TIMEOUT_MESSAGE.to_string()));
}
