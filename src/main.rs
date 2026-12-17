use ara1167::grafico::chart_svg;
use ara1167::json::parse_entries;
use ara1167::nucleo::{demo_entries, summarize, summary_json, Summary};
use ara1167::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1167 — Diário de Cuidadores (demo, 2026-12-17)",
        "es" => "ARA 1167 — Diario de Cuidadores (demo, 2026-12-17)",
        _ => "ARA 1167 — Caregiver Diary (demo, 2026-12-17)",
    };
    println!("{}", title);
    for d in &s.series {
        println!(
            "- {} wellbeing {:>5.2} {:<10} sleep {:.1}h fatigue {:.1} mood {:.1} symptoms {:.0} tasks {:.0}/{:.0}",
            d.date, d.wellbeing, d.level, d.sleep, d.fatigue, d.mood, d.symptoms,
            d.tasks_done, d.tasks_total
        );
    }
    println!(
        "{} days · mean wellbeing {:.2} · mean sleep {:.2}h · tasks {:.0}/{:.0} ({:.1}%) · trend {} ({:+.2}) · best {} · hardest {}",
        s.days, s.mean_wellbeing, s.mean_sleep, s.tasks_done, s.tasks_total,
        s.completion_pct, s.trend, s.trend_delta, s.best_day, s.worst_day
    );
    println!(
        "gentle alerts: {}",
        if s.alerts.is_empty() { "none".to_string() } else { s.alerts.join(", ") }
    );
    println!("Note: a diary organizer only — it does not replace a health professional. Worrying symptoms need medical care.");
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11670").expect("bind 127.0.0.1:11670");
    println!("ARA 1167 Caregiver Diary at http://127.0.0.1:11670");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1167\",\"porta\":11670}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = summarize(&demo_entries()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/summarize") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_entries(body).and_then(|e| summarize(&e)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1167 1.0.0"),
        "demo" => show(&summarize(&demo_entries()).unwrap(), lang),
        "summarize" | "resumir" => {
            let path = args.get(1).expect("usage: ara1167 summarize exemplo/diario.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let entries = parse_entries(&raw).expect("parse entries");
            show(&summarize(&entries).expect("summarize"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_entries())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | summarize <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
