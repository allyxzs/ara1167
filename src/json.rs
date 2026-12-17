//! Minimal JSON helpers (no external crates): parse diary entries, escape strings.
use crate::nucleo::Entry;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"entries":[{...}, ...]} (also accepts a bare array).
/// Each entry: date, sleep, fatigue, mood, symptoms, tasks_done, tasks_total.
pub fn parse_entries(input: &str) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(date) = field_str(obj, "date") {
                            out.push(Entry {
                                date,
                                sleep: field_num(obj, "sleep").ok_or("missing sleep")?,
                                fatigue: field_num(obj, "fatigue").ok_or("missing fatigue")?,
                                mood: field_num(obj, "mood").ok_or("missing mood")?,
                                symptoms: field_num(obj, "symptoms").unwrap_or(0.0),
                                tasks_done: field_num(obj, "tasks_done").unwrap_or(0.0),
                                tasks_total: field_num(obj, "tasks_total").unwrap_or(0.0),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no entries found".into());
    }
    Ok(out)
}
