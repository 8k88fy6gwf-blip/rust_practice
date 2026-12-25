//! Project 11 — Cron Job Scheduler (Expression Parser & Matcher) — Reference Solution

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

fn parse_field(field: &str, min: u8, max: u8) -> Result<Vec<bool>, String> {
    let mut table = vec![false; usize::from(max) + 1];
    for part in field.split(',') {
        if part.is_empty() {
            return Err(format!("empty cron field segment in '{field}'"));
        }
        let (range_part, step) = match part.split_once('/') {
            Some((r, s)) => {
                let st: usize = s
                    .parse()
                    .map_err(|_| format!("invalid cron step '{s}'"))?;
                if st == 0 {
                    return Err("cron step must be >= 1".to_string());
                }
                (r, st)
            }
            None => (part, 1),
        };

        let (start, end) = if range_part == "*" {
            (min, max)
        } else if let Some((a, b)) = range_part.split_once('-') {
            let s: u8 = a.parse().map_err(|_| format!("invalid value '{a}'"))?;
            let e: u8 = b.parse().map_err(|_| format!("invalid value '{b}'"))?;
            if s < min || e > max || s > e {
                return Err(format!("range {s}-{e} out of bounds {min}..={max}"));
            }
            (s, e)
        } else {
            let v: u8 = range_part
                .parse()
                .map_err(|_| format!("invalid value '{range_part}'"))?;
            if v < min || v > max {
                return Err(format!("value {v} out of bounds {min}..={max}"));
            }
            (v, if part.contains('/') { max } else { v })
        };

        let mut v = usize::from(start);
        let end_u = usize::from(end);
        while v <= end_u {
            table[v] = true;
            v += step;
        }
    }
    Ok(table)
}

impl CronExpr {
    /// Parses a 5-field cron expression string.
    pub fn parse(expr: &str) -> Result<Self, String> {
        let fields: Vec<&str> = expr.split_whitespace().collect();
        if fields.len() != 5 {
            return Err(format!("expected 5 cron fields, got {}", fields.len()));
        }
        Ok(Self {
            minutes: parse_field(fields[0], 0, 59)?,
            hours: parse_field(fields[1], 0, 23)?,
            doms: parse_field(fields[2], 1, 31)?,
            months: parse_field(fields[3], 1, 12)?,
            dows: parse_field(fields[4], 0, 6)?,
        })
    }

    /// Returns `true` if `time` satisfies all 5 fields of this cron expression.
    pub fn matches(&self, time: CronTime) -> bool {
        let check = |t: &[bool], v: u8| t.get(usize::from(v)).copied().unwrap_or(false);
        check(&self.minutes, time.minute)
            && check(&self.hours, time.hour)
            && check(&self.doms, time.dom)
            && check(&self.months, time.month)
            && check(&self.dows, time.dow)
    }
}
