//! Layout and behaviour values the front end uses.
//! The front end asks for these at start-up and draws the graph and commit box with them.
//! Graph values are the row height, node size and edge arc sizes.

use serde::Serialize;

pub const COMMIT_NODE_DIAMETER: u32 = 22;
pub const AVATAR_INNER_DIAMETER: u32 = 18;
pub const GRAPH_LANE_WIDTH: u32 = 22;
pub const GRAPH_GUTTER_WIDTH: u32 = 28;
pub const GRAPH_ZONE_PADDING: u32 = 3;
pub const GRAPH_ZONE_DEFAULT_WIDTH: u32 = 150;
pub const GRAPH_ZONE_MIN_WIDTH: u32 = 34;
pub const REF_ZONE_DEFAULT_WIDTH: u32 = 130;
pub const REF_ZONE_MIN_WIDTH: u32 = 32;
pub const REF_ZONE_MARGIN_LEFT: u32 = 2;
pub const LEFT_PANEL_TO_GRAPH_GAP: u32 = 7;
pub const REF_ZONE_MARGIN_RIGHT: u32 = 6;
pub const REF_ZONE_MAX_REFS: u32 = 100;
pub const MESSAGE_ZONE_DEFAULT_WIDTH: u32 = 300;
pub const MESSAGE_ZONE_MIN_WIDTH: u32 = 50;
pub const INLINE_SUMMARY_MARGIN_LEFT: u32 = 10;
pub const GRAPH_HEADER_ROW_HEIGHT: u32 = 26;
pub const GRAPH_ROW_HEIGHT: u32 = 28;
pub const GRAPH_ROW_INNER_HEIGHT: u32 = 22;
pub const EDGE_ARC_RADIUS: u32 = 11;
pub const NODE_MIN_ALPHA_PERCENT: u32 = 50;
pub const SHORT_SHA_LENGTH: u32 = 6;
pub const DEFAULT_AVATAR_BACKGROUND: &str = "#199489";
/// Diff defaults (libgit2 conventions):
/// version 1, flags 0, context_lines 3, interhunk_lines 0.
pub const DIFF_CONTEXT_LINES: u32 = 3;
pub const DIFF_INTERHUNK_LINES: u32 = 0;
/// Binary check: only the first 8000 bytes are examined.
pub const BINARY_CHECK_BYTES: usize = 8000;
/// Text test: binary when (printable >> 7) < non-printable,
/// i.e. more than one control character per 128 printable ones.
pub const BINARY_PRINTABLE_SHIFT: u32 = 7;
/// An unset or out-of-range rename similarity becomes 50%.
/// Used for status lists.
pub const STATUS_RENAME_THRESHOLD: u32 = 50;
/// Merge rename similarity 50%, default candidate limit 1000.
/// A positive configured limit replaces this default; it is not a hard maximum.
pub const MERGE_RENAME_THRESHOLD: u32 = 50;
pub const MERGE_RENAME_LIMIT: u32 = 1000;
/// Default email prefix and first sequence number.
pub const PATCH_SUBJECT_PREFIX: &str = "PATCH";
pub const PATCH_START_NUMBER: usize = 1;
/// Relative time units: unit lengths in seconds, largest first, with the colour of each.
pub const TIME_YEAR_SECS: u32 = 31556736;
pub const TIME_MONTH_SECS: u32 = 2630016;
pub const TIME_WEEK_SECS: u32 = 604800;
pub const TIME_DAY_SECS: u32 = 86400;
pub const TIME_HOUR_SECS: u32 = 3600;
pub const TIME_MINUTE_SECS: u32 = 60;
pub const LAZY_LOAD_OFFSET: u32 = 1400;
pub const INITIAL_COMMITS: usize = 2000;
/// Commits listed in File History before "Go Deeper".
pub const FILE_HISTORY_MAX: usize = 500;
pub const AUTHOR_ZONE_DEFAULT_WIDTH: u32 = 130;
pub const DATE_TIME_ZONE_DEFAULT_WIDTH: u32 = 130;
pub const SHA_ZONE_WIDTH: u32 = 100;
pub const CHANGES_ZONE_DEFAULT_WIDTH: u32 = 200;
pub const STATS_ADDED_COLOR: &str = "#347d39";
pub const STATS_DELETED_COLOR: &str = "#c93c37";
pub const STATS_FILES_COLOR: &str = "#e2c08d";
pub const CONFLICT_A_COLOR: &str = "#15a0bf";
pub const CONFLICT_B_COLOR: &str = "#f2ca33";
pub const CONFLICT_OUTPUT_COLOR: &str = "#c517b6";
/// Characters the commit summary counter counts down from.
pub const COMMIT_SUMMARY_COUNTER: u32 = 72;
pub const AUTO_FETCH_INTERVAL_MIN: u32 = 1;
/// Zoom steps, largest first: zoom in / out moves to the next entry, and Preferences > UI Customization >
/// UI Scale offers the same common sizes.
pub const ZOOM_FACTORS: [f32; 11] = [3.0, 2.5, 2.0, 1.75, 1.5, 1.25, 1.1, 1.0, 0.9, 0.8, 0.75];
pub const DEFAULT_ZOOM_FACTOR: f32 = 1.0;

/// Working-folder watcher debounce.
pub const WORKDIR_WATCH_DEBOUNCE_MS: u32 = 2000;
/// .git-folder watcher debounce.
pub const GITDIR_WATCH_DEBOUNCE_MS: u32 = 200;
/// A debounce must be between 1 and 60000 ms.
pub const WATCH_DEBOUNCE_MIN_MS: u32 = 1;
pub const WATCH_DEBOUNCE_MAX_MS: u32 = 60000;

pub const TOOLBAR_LEFT_MAX: u32 = 369;
pub const TOOLBAR_CENTER_WIDTH: u32 = 461;
pub const TAB_SLIDE_TIME_MS: u32 = 250;
pub const WIP_BOX_STATS_SPACE: u32 = 75;

#[derive(Serialize, Clone)]
pub struct Metrics {
    pub node: u32,
    pub avatar_inner: u32,
    pub lane: u32,
    pub gutter: u32,
    pub pad: u32,
    pub graph_zone: u32,
    pub ref_zone: u32,
    pub ref_zone_min: u32,
    pub ref_margin_left: u32,
    pub ref_margin_right: u32,
    pub ref_max: u32,
    pub message_zone: u32,
    pub message_min: u32,
    pub summary_margin: u32,
    pub header: u32,
    pub row: u32,
    pub row_inner: u32,
    pub arc_radius: u32,
    pub min_alpha: u32,
    pub sha_len: u32,
    pub avatar_bg: String,
    pub summary_counter: u32,
    pub auto_fetch_min: u32,
    pub zoom_factors: Vec<f32>,
    pub lazy_offset: u32,
    pub conflict_a: String,
    pub conflict_b: String,
    pub conflict_output: String,
    pub time_units: Vec<(u32, String, String)>,
    pub initial_commits: u32,
    pub author_zone: u32,
    pub date_zone: u32,
    pub sha_zone: u32,
    pub changes_zone: u32,
    pub stats_added: String,
    pub stats_deleted: String,
    pub stats_files: String,
    pub default_zoom: f32,
    pub toolbar_left_max: u32,
    pub toolbar_center: u32,
    pub tab_slide_ms: u32,
    pub wip_stats_space: u32,
}

pub fn metrics() -> Metrics {
    Metrics {
        node: COMMIT_NODE_DIAMETER,
        avatar_inner: AVATAR_INNER_DIAMETER,
        lane: GRAPH_LANE_WIDTH,
        gutter: GRAPH_GUTTER_WIDTH,
        pad: GRAPH_ZONE_PADDING,
        graph_zone: GRAPH_ZONE_DEFAULT_WIDTH,
        ref_zone: REF_ZONE_DEFAULT_WIDTH,
        ref_zone_min: REF_ZONE_MIN_WIDTH,
        ref_margin_left: REF_ZONE_MARGIN_LEFT + LEFT_PANEL_TO_GRAPH_GAP,
        ref_margin_right: REF_ZONE_MARGIN_RIGHT,
        ref_max: REF_ZONE_MAX_REFS,
        message_zone: MESSAGE_ZONE_DEFAULT_WIDTH,
        message_min: MESSAGE_ZONE_MIN_WIDTH,
        summary_margin: INLINE_SUMMARY_MARGIN_LEFT,
        header: GRAPH_HEADER_ROW_HEIGHT,
        row: GRAPH_ROW_HEIGHT,
        row_inner: GRAPH_ROW_INNER_HEIGHT,
        arc_radius: EDGE_ARC_RADIUS,
        min_alpha: NODE_MIN_ALPHA_PERCENT,
        sha_len: SHORT_SHA_LENGTH,
        avatar_bg: DEFAULT_AVATAR_BACKGROUND.to_string(),
        summary_counter: COMMIT_SUMMARY_COUNTER,
        toolbar_left_max: TOOLBAR_LEFT_MAX,
        toolbar_center: TOOLBAR_CENTER_WIDTH,
        tab_slide_ms: TAB_SLIDE_TIME_MS,
        wip_stats_space: WIP_BOX_STATS_SPACE,
        auto_fetch_min: AUTO_FETCH_INTERVAL_MIN,
        zoom_factors: ZOOM_FACTORS.to_vec(),
        lazy_offset: LAZY_LOAD_OFFSET,
        conflict_a: CONFLICT_A_COLOR.to_string(),
        conflict_b: CONFLICT_B_COLOR.to_string(),
        conflict_output: CONFLICT_OUTPUT_COLOR.to_string(),
        time_units: vec![
            (TIME_YEAR_SECS, "y".into(), "red".into()),
            (TIME_MONTH_SECS, "M".into(), "red".into()),
            (TIME_WEEK_SECS, "w".into(), "red".into()),
            (TIME_DAY_SECS, "d".into(), "orange".into()),
            (TIME_HOUR_SECS, "h".into(), "green".into()),
            (TIME_MINUTE_SECS, "m".into(), "green".into()),
        ],
        initial_commits: INITIAL_COMMITS as u32,
        author_zone: AUTHOR_ZONE_DEFAULT_WIDTH,
        date_zone: DATE_TIME_ZONE_DEFAULT_WIDTH,
        sha_zone: SHA_ZONE_WIDTH,
        changes_zone: CHANGES_ZONE_DEFAULT_WIDTH,
        stats_added: STATS_ADDED_COLOR.to_string(),
        stats_deleted: STATS_DELETED_COLOR.to_string(),
        stats_files: STATS_FILES_COLOR.to_string(),
        default_zoom: DEFAULT_ZOOM_FACTOR,
    }
}
