use crate::nucleo::{summarize, Entry};

/// Vertical wellbeing bars per day (royal blue), deterministic byte-for-byte.
pub fn chart_svg(entries: &[Entry]) -> String {
    let s = summarize(entries).expect("demo entries are valid");
    let color = |lvl: &str| match lvl {
        "steady" => "#38bdf8",
        "watch" => "#2563eb",
        "strained" => "#7c3aed",
        _ => "#f43f5e",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Caregiver wellbeing by day\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#060d2e\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#eaf1ff\">ARA 1167 — Caregiver wellbeing by day (0-10)</text>\n");
    // baseline + gridlines
    for g in 0..=2 {
        let y = 380 - g * 140;
        out.push_str(&format!(
            "<line x1=\"40\" y1=\"{}\" x2=\"840\" y2=\"{}\" stroke=\"#2b3f8f\" stroke-width=\"1\"/>\n",
            y, y
        ));
    }
    let n = s.series.len().max(1);
    let slot = 800.0 / n as f64;
    for (i, d) in s.series.iter().enumerate() {
        let bw = (slot * 0.58).min(86.0);
        let x = 40.0 + slot * i as f64 + (slot - bw) / 2.0;
        let h = d.wellbeing / 10.0 * 280.0;
        let y = 380.0 - h;
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"10\" fill=\"{}\"/>",
            x, y, bw, h, color(d.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"17\" font-weight=\"700\" fill=\"#ffffff\">{:.2}</text>",
            x + bw / 2.0, y - 10.0, d.wellbeing
        ));
        let short = if d.date.len() >= 10 { &d.date[5..10] } else { &d.date };
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"408\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" fill=\"#b9ccff\">{}</text>\n",
            x + bw / 2.0, short
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"442\" font-family=\"monospace\" font-size=\"15\" fill=\"#8fb0ff\">mean {:.2} · trend {} ({:+.2}) · alerts: {}</text>\n",
        s.mean_wellbeing,
        s.trend,
        s.trend_delta,
        if s.alerts.is_empty() { "none".to_string() } else { s.alerts.join(", ") }
    ));
    out.push_str("</svg>\n");
    out
}
