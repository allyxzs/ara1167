use ara1167::grafico::chart_svg;
use ara1167::json::parse_entries;
use ara1167::nucleo::{demo_entries, level, summarize, summary_json, wellbeing, Entry};
use ara1167::web::PAGE;

#[test]
fn demo_week() {
    let s = summarize(&demo_entries()).unwrap();
    assert_eq!(s.days, 7);
    assert_eq!(s.best_day, "2026-12-17");
    assert_eq!(s.worst_day, "2026-12-14");
    assert_eq!(s.trend, "improving");
    assert!(s.trend_delta >= 0.5);
    assert_eq!(s.tasks_done, 42.0);
    assert_eq!(s.tasks_total, 57.0);
    assert!(s.alerts.contains(&"short_sleep"));
    assert!(s.alerts.contains(&"high_fatigue"));
    assert!(s.alerts.contains(&"many_symptoms"));
    assert!(s.series[6].wellbeing > s.series[3].wellbeing);
}

#[test]
fn levels() {
    assert_eq!(level(8.0), "steady");
    assert_eq!(level(6.0), "watch");
    assert_eq!(level(4.0), "strained");
    assert_eq!(level(2.0), "overload");
}

#[test]
fn wellbeing_bounds() {
    let great = Entry {
        date: "2026-12-17".into(), sleep: 8.0, fatigue: 0.0, mood: 10.0,
        symptoms: 0.0, tasks_done: 5.0, tasks_total: 5.0,
    };
    assert_eq!(wellbeing(&great), 10.0);
    let rough = Entry {
        date: "2026-12-17".into(), sleep: 0.0, fatigue: 10.0, mood: 0.0,
        symptoms: 9.0, tasks_done: 0.0, tasks_total: 5.0,
    };
    assert_eq!(wellbeing(&rough), 0.0);
}

#[test]
fn errors() {
    assert!(summarize(&[]).is_err());
    let bad = vec![Entry {
        date: "2026-12-17".into(), sleep: 7.0, fatigue: 11.0, mood: 5.0,
        symptoms: 0.0, tasks_done: 1.0, tasks_total: 2.0,
    }];
    assert!(summarize(&bad).is_err());
    let bad_tasks = vec![Entry {
        date: "2026-12-17".into(), sleep: 7.0, fatigue: 5.0, mood: 5.0,
        symptoms: 0.0, tasks_done: 3.0, tasks_total: 2.0,
    }];
    assert!(summarize(&bad_tasks).is_err());
    assert!(parse_entries("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/diario.json").unwrap();
    let entries = parse_entries(&raw).unwrap();
    assert_eq!(entries.len(), 7);
    let s = summarize(&entries).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"agent\":\"ara1167\""));
    assert!(j.contains("\"trend\":\"improving\""));
    assert!(j.contains("\"best_day\":\"2026-12-17\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_entries()), chart_svg(&demo_entries()));
    let svg = chart_svg(&demo_entries());
    assert!(svg.contains("12-17"));
    assert!(svg.contains("#2563eb") || svg.contains("#38bdf8"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1167-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears exactly 3x.
    for key in [
        "title", "subtitle", "week", "daydetail", "sleep", "fatigue", "mood",
        "symptoms", "tasks", "wellbeing", "steady", "watch", "strained",
        "overload", "meanwell", "meansleep", "completion", "trend",
        "improving", "stable", "declining", "alerts", "noalerts",
        "short_sleep", "high_fatigue", "low_mood", "many_symptoms",
        "declining_trend", "tasks_piling_up", "try", "tryhint", "summarize",
        "limits", "ok", "err", "hours", "best", "worst", "days",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key} appears {n} times, expected 3 (en/pt/es)");
    }
    // Health disclaimer present in all three languages on the page.
    assert!(PAGE.contains("does not replace a health professional"));
    assert!(PAGE.contains("não substitui um profissional de saúde"));
    assert!(PAGE.contains("no sustituye a un profesional de salud"));
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md", "README.pt-BR.md", "README.es.md",
            "assets/demo.gif", "assets/logo.svg", "assets/print.png",
            "assets/grafico.svg", "11670",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("does not replace a health professional"));
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    assert!(pt.contains("não substitui um profissional de saúde"));
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(es.contains("no sustituye a un profesional de salud"));
}
