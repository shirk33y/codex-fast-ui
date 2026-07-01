// Re-exports for hooks
pub mod auto_scroll;
pub mod diff;
pub mod run_status;
pub mod terminal;

pub use auto_scroll::{use_auto_scroll, AutoScrollMode, AutoScrollState};
pub use diff::{render_colored_diff, DiffLine};
pub use run_status::{derive_run_status, RunStatus, RunStatusKind};
pub use terminal::{collapse_tool_output, strip_ansi};
