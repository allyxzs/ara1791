use ara1791::{chart_svg, demo_items, parse_items, summarize, summary_json, verdict, PAGE, PORT};
use std::io::{Read, Write};
use std::net::TcpListener;
fn show(items: &[ara1791::Item], lang: &str) {
    let title = match lang { "pt" => "ARA 1791 — Planejador de Ingresso e Dia de Jogo (demo, 2026-12-18)",
        "es" => "ARA 1791 — Planificador de Entradas y Día de Partido (demo, 2026-12-18)",
        _ => "ARA 1791 — Ticket and Matchday Planner (demo, 2026-12-18)" };
    println!("{}", title);
    let s = summarize(items).unwrap();
    for r in &s.rows { println!("- {:<28} {:>6.2}  {}", r.name, r.score, verdict(r.score, lang)); }
    println!("{} items · average {:.2} · best {}", s.count, s.average, s.best);
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1791 Ticket and Matchday Planner at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
        }
        let text = String::from_utf8_lossy(&raw).to_string();
        let first = text.lines().next().unwrap_or("").to_string();
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1791\",\"porta\":{}}}", PORT));
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &summary_json(&summarize(&demo_items()).unwrap()));
        } else if first.starts_with("POST /api/plan") {
            match parse_items(&body).and_then(|it| summarize(&it)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1791 1.0.0"),
        Some("demo") => show(&demo_items(), lang),
        Some("plan") => {
            let path = args.get(1).expect("usage: plan <file.json>");
            let text = std::fs::read_to_string(path).expect("read input file");
            match parse_items(&text).and_then(|it| { show(&it, lang); summarize(&it) }) {
                Ok(_) => {} Err(e) => { eprintln!("error: {}", e); std::process::exit(2); }
            }
        }
        Some("grafico") => {
            let svg = chart_svg();
            match args.get(1) { Some(p) => std::fs::write(p, svg).expect("write grafico"), None => print!("{}", svg) }
        }
        Some("serve") => serve(),
        _ => println!("ARA 1791 Ticket and Matchday Planner\nusage: demo [--lang en|pt|es] | plan <file.json> | grafico [path] | serve | --version"),
    }
}
