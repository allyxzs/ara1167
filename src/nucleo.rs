//! Core of ARA 1167 Caregiver Diary: daily entries, weekly trend, gentle alerts.
//!
//! A diary organizer only. It does not diagnose anything and does not
//! replace a health professional; worrying symptoms need real care.

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub date: String,
    pub sleep: f64,      // hours, 0..=16
    pub fatigue: f64,    // 0..=10 (10 = exhausted)
    pub mood: f64,       // 0..=10 (10 = great)
    pub symptoms: f64,   // count of symptoms noted that day, 0..=20
    pub tasks_done: f64,
    pub tasks_total: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DayScore {
    pub date: String,
    pub sleep: f64,
    pub fatigue: f64,
    pub mood: f64,
    pub symptoms: f64,
    pub tasks_done: f64,
    pub tasks_total: f64,
    pub wellbeing: f64, // 0..=10, higher is steadier
    pub level: &'static str, // steady|watch|strained|overload
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub days: usize,
    pub mean_wellbeing: f64,
    pub mean_sleep: f64,
    pub mean_fatigue: f64,
    pub mean_mood: f64,
    pub total_symptoms: f64,
    pub tasks_done: f64,
    pub tasks_total: f64,
    pub completion_pct: f64,
    pub trend_delta: f64, // second half minus first half wellbeing
    pub trend: &'static str, // improving|stable|declining
    pub best_day: String,
    pub worst_day: String,
    pub alerts: Vec<&'static str>,
    pub series: Vec<DayScore>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Wellbeing 0..=10: sleep 30%, low fatigue 30%, mood 25%, tasks 15%,
/// minus a small penalty per symptom noted (capped).
pub fn wellbeing(e: &Entry) -> f64 {
    let sleep_score = (e.sleep.min(8.0) / 8.0) * 10.0;
    let task_score = if e.tasks_total > 0.0 {
        (e.tasks_done / e.tasks_total) * 10.0
    } else {
        10.0
    };
    let raw = sleep_score * 0.30
        + (10.0 - e.fatigue) * 0.30
        + e.mood * 0.25
        + task_score * 0.15
        - e.symptoms.min(5.0) * 0.4;
    round2(raw.clamp(0.0, 10.0))
}

pub fn level(score: f64) -> &'static str {
    if score >= 7.0 {
        "steady"
    } else if score >= 5.0 {
        "watch"
    } else if score >= 3.5 {
        "strained"
    } else {
        "overload"
    }
}

pub fn summarize(entries: &[Entry]) -> Result<Summary, String> {
    if entries.is_empty() {
        return Err("no entries".into());
    }
    let mut series = Vec::new();
    for e in entries {
        if e.date.is_empty() {
            return Err("entry without date".into());
        }
        if !(0.0..=16.0).contains(&e.sleep) {
            return Err(format!("sleep out of 0..16 on {}", e.date));
        }
        for (name, v) in [("fatigue", e.fatigue), ("mood", e.mood)] {
            if !(0.0..=10.0).contains(&v) {
                return Err(format!("{} out of 0..10 on {}", name, e.date));
            }
        }
        if !(0.0..=20.0).contains(&e.symptoms) {
            return Err(format!("symptoms out of 0..20 on {}", e.date));
        }
        if e.tasks_total < 0.0 || e.tasks_done < 0.0 || e.tasks_done > e.tasks_total {
            return Err(format!("tasks_done exceeds tasks_total on {}", e.date));
        }
        let w = wellbeing(e);
        series.push(DayScore {
            date: e.date.clone(),
            sleep: e.sleep,
            fatigue: e.fatigue,
            mood: e.mood,
            symptoms: e.symptoms,
            tasks_done: e.tasks_done,
            tasks_total: e.tasks_total,
            wellbeing: w,
            level: level(w),
        });
    }
    // Chronological order by ISO date string.
    series.sort_by(|a, b| a.date.cmp(&b.date));
    let n = series.len() as f64;
    let mean = |f: &dyn Fn(&DayScore) -> f64| round2(series.iter().map(f).sum::<f64>() / n);
    let tasks_done: f64 = series.iter().map(|d| d.tasks_done).sum();
    let tasks_total: f64 = series.iter().map(|d| d.tasks_total).sum();
    let completion_pct = if tasks_total > 0.0 {
        round2(tasks_done / tasks_total * 100.0)
    } else {
        100.0
    };
    // Trend: mean wellbeing of second half minus first half.
    let half = series.len() / 2;
    let trend_delta = if half == 0 {
        0.0
    } else {
        let first: f64 = series[..half].iter().map(|d| d.wellbeing).sum::<f64>() / half as f64;
        let rest = &series[half..];
        let second: f64 = rest.iter().map(|d| d.wellbeing).sum::<f64>() / rest.len() as f64;
        round2(second - first)
    };
    let trend = if trend_delta >= 0.5 {
        "improving"
    } else if trend_delta <= -0.5 {
        "declining"
    } else {
        "stable"
    };
    let best = series
        .iter()
        .max_by(|a, b| a.wellbeing.partial_cmp(&b.wellbeing).unwrap())
        .unwrap()
        .date
        .clone();
    let worst = series
        .iter()
        .min_by(|a, b| a.wellbeing.partial_cmp(&b.wellbeing).unwrap())
        .unwrap()
        .date
        .clone();
    // Gentle, non-diagnostic alerts.
    let mut alerts: Vec<&'static str> = Vec::new();
    if series.iter().filter(|d| d.sleep < 6.0).count() >= 2 {
        alerts.push("short_sleep");
    }
    if series.iter().filter(|d| d.fatigue >= 8.0).count() >= 2 {
        alerts.push("high_fatigue");
    }
    if series.iter().filter(|d| d.mood <= 3.0).count() >= 2 {
        alerts.push("low_mood");
    }
    if series.iter().any(|d| d.symptoms >= 3.0) {
        alerts.push("many_symptoms");
    }
    if trend == "declining" {
        alerts.push("declining_trend");
    }
    if completion_pct < 60.0 {
        alerts.push("tasks_piling_up");
    }
    Ok(Summary {
        days: series.len(),
        mean_wellbeing: mean(&|d| d.wellbeing),
        mean_sleep: mean(&|d| d.sleep),
        mean_fatigue: mean(&|d| d.fatigue),
        mean_mood: mean(&|d| d.mood),
        total_symptoms: series.iter().map(|d| d.symptoms).sum(),
        tasks_done,
        tasks_total,
        completion_pct,
        trend_delta,
        trend,
        best_day: best,
        worst_day: worst,
        alerts,
        series,
    })
}

/// Deterministic fictional demo week (reference date 2026-12-17).
pub fn demo_entries() -> Vec<Entry> {
    let mk = |date: &str, sleep, fatigue, mood, symptoms, done, total| Entry {
        date: date.into(),
        sleep,
        fatigue,
        mood,
        symptoms,
        tasks_done: done,
        tasks_total: total,
    };
    vec![
        mk("2026-12-11", 6.0, 6.0, 5.0, 1.0, 5.0, 7.0),
        mk("2026-12-12", 6.0, 6.0, 6.0, 1.0, 7.0, 8.0),
        mk("2026-12-13", 5.0, 8.0, 4.0, 2.0, 5.0, 9.0),
        mk("2026-12-14", 4.5, 9.0, 3.0, 3.0, 4.0, 9.0),
        mk("2026-12-15", 6.5, 6.0, 5.0, 1.0, 6.0, 8.0),
        mk("2026-12-16", 7.0, 5.0, 6.0, 1.0, 7.0, 8.0),
        mk("2026-12-17", 7.5, 4.0, 7.0, 0.0, 8.0, 8.0),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .series
        .iter()
        .map(|d| {
            format!(
                "{{\"date\":\"{}\",\"sleep\":{},\"fatigue\":{},\"mood\":{},\"symptoms\":{},\"tasks_done\":{},\"tasks_total\":{},\"wellbeing\":{},\"level\":\"{}\"}}",
                crate::json::escape(&d.date),
                d.sleep, d.fatigue, d.mood, d.symptoms, d.tasks_done, d.tasks_total,
                d.wellbeing, d.level
            )
        })
        .collect();
    let alerts: Vec<String> = s.alerts.iter().map(|a| format!("\"{}\"", a)).collect();
    format!(
        "{{\"agent\":\"ara1167\",\"date\":\"2026-12-17\",\"days\":{},\"mean_wellbeing\":{},\"mean_sleep\":{},\"mean_fatigue\":{},\"mean_mood\":{},\"total_symptoms\":{},\"tasks_done\":{},\"tasks_total\":{},\"completion_pct\":{},\"trend_delta\":{},\"trend\":\"{}\",\"best_day\":\"{}\",\"worst_day\":\"{}\",\"alerts\":[{}],\"series\":[{}]}}",
        s.days, s.mean_wellbeing, s.mean_sleep, s.mean_fatigue, s.mean_mood,
        s.total_symptoms, s.tasks_done, s.tasks_total, s.completion_pct,
        s.trend_delta, s.trend, crate::json::escape(&s.best_day),
        crate::json::escape(&s.worst_day), alerts.join(","), items.join(",")
    )
}
