use zapfast_android::health_check;

#[test]
fn health_check_reports_ready() {
    assert_eq!(health_check(), "zapfast-android ready");
}
