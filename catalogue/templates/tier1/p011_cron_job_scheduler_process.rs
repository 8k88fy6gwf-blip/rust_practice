//! Project 11 — Cron Job Scheduler (Expression Parser & Matcher)
//!
//! 5-field cron parser (`minute hour dom month dow`) supporting `*`, `*/step`,
//! single values, ranges `a-b`, stepped ranges `a-b/step`, and comma lists.

/// Simple calendar timestamp with minute resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CronTime {
    pub minute: u8, // 0..=59
    pub hour: u8,   // 0..=23
    pub dom: u8,    // 1..=31
    pub month: u8,  // 1..=12
    pub dow: u8,    // 0..=6 (0 = Sunday)
}

/// A parsed 5-field cron schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpr {
    minutes: Vec<bool>,
    hours: Vec<bool>,
    doms: Vec<bool>,
    months: Vec<bool>,
    dows: Vec<bool>,
}

impl CronExpr {
    /// Parses a 5-field cron expression string.
    pub fn parse(expr: &str) -> Result<Self, String> {
        todo!("split into 5 whitespace-separated fields and parse each within its valid bounds")
    }

    /// Returns `true` if `time` satisfies all 5 fields of this cron expression.
    pub fn matches(&self, time: CronTime) -> bool {
        todo!("check boolean lookup tables for minute, hour, dom, month, dow")
    }
}
