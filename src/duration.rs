pub fn fmt_elapsed_compact_ms(ms: i64) -> String {
    fmt_elapsed_compact_seconds((ms.max(0) / 1000) as u64)
}

pub fn fmt_elapsed_compact_ms_u64(ms: u64) -> String {
    fmt_elapsed_compact_seconds(ms / 1000)
}

pub fn fmt_elapsed_compact_seconds(seconds: u64) -> String {
    if seconds < 60 {
        return format!("{seconds}s");
    }
    if seconds < 3600 {
        return format!("{}m {:02}s", seconds / 60, seconds % 60);
    }
    format!(
        "{}h {:02}m {:02}s",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

#[cfg(test)]
#[path = "duration_test.rs"]
mod duration_test;
