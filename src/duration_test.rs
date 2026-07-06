use super::{fmt_elapsed_compact_ms, fmt_elapsed_compact_ms_u64, fmt_elapsed_compact_seconds};

#[test]
fn formats_elapsed_like_tui_status_indicator() {
    assert_eq!(fmt_elapsed_compact_seconds(0), "0s");
    assert_eq!(fmt_elapsed_compact_seconds(59), "59s");
    assert_eq!(fmt_elapsed_compact_seconds(60), "1m 00s");
    assert_eq!(fmt_elapsed_compact_seconds(61), "1m 01s");
    assert_eq!(fmt_elapsed_compact_seconds(3 * 60 + 5), "3m 05s");
    assert_eq!(fmt_elapsed_compact_seconds(59 * 60 + 59), "59m 59s");
    assert_eq!(fmt_elapsed_compact_seconds(3600), "1h 00m 00s");
    assert_eq!(fmt_elapsed_compact_seconds(3600 + 60 + 1), "1h 01m 01s");
    assert_eq!(
        fmt_elapsed_compact_seconds(25 * 3600 + 2 * 60 + 3),
        "25h 02m 03s"
    );
}

#[test]
fn formats_millisecond_inputs() {
    assert_eq!(fmt_elapsed_compact_ms(-1000), "0s");
    assert_eq!(fmt_elapsed_compact_ms(61_500), "1m 01s");
    assert_eq!(fmt_elapsed_compact_ms_u64(3_605_999), "1h 00m 05s");
}
