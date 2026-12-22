use crate::daemon::media_info::Resolution;

#[test]
fn resolution_ratio_str_correct() {
    assert_eq!(Resolution::new(1920, 1080).ratio_str(), String::from("16:9"));
    assert_eq!(Resolution::new(3840, 2160).ratio_str(), String::from("16:9"));
    assert_eq!(Resolution::new(77, 143).ratio_str(), String::from("7:13"));
    assert_eq!(Resolution::new(0, 0).ratio_str(), String::from("0:0"));
    assert_eq!(Resolution::new(0, 42).ratio_str(), String::from("0:1"));
    assert_eq!(Resolution::new(42, 0).ratio_str(), String::from("1:0"));
    assert_eq!(Resolution::new(u32::MAX, u32::MAX).ratio_str(), String::from("1:1"));
}
