use std::io::{Read, Write};
use std::net::TcpListener;

use ara1603::nucleo;
use ara1603::web::PAGE;

const PORT: u16 = 16030;
const CHART: &str = r###"<svg xmlns="http://www.w3.org/2000/svg" width="845" height="360" viewBox="0 0 845 360"><rect width="845" height="360" fill="#0a101c"/><text x="36" y="44" font-family="sans-serif" font-size="22" font-weight="bold" fill="#ffffff">Household pH values</text><rect x="70" y="254.29" width="62" height="45.71" rx="8" fill="#f472b6"/><text x="101" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">lemon</text><text x="101" y="246.29" text-anchor="middle" font-size="13" fill="#ffffff">2.4</text><rect x="175" y="244.76" width="62" height="55.24" rx="8" fill="#f472b6"/><text x="206" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">vinegar</text><text x="206" y="236.76" text-anchor="middle" font-size="13" fill="#ffffff">2.9</text><rect x="280" y="204.76" width="62" height="95.24" rx="8" fill="#f472b6"/><text x="311" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">coffee</text><text x="311" y="196.76" text-anchor="middle" font-size="13" fill="#ffffff">5</text><rect x="385" y="174.29" width="62" height="125.71" rx="8" fill="#f472b6"/><text x="416" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">milk</text><text x="416" y="166.29" text-anchor="middle" font-size="13" fill="#ffffff">6.6</text><rect x="490" y="166.67" width="62" height="133.33" rx="8" fill="#f472b6"/><text x="521" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">water</text><text x="521" y="158.67" text-anchor="middle" font-size="13" fill="#ffffff">7</text><rect x="595" y="119.05" width="62" height="180.95" rx="8" fill="#f472b6"/><text x="626" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">soap</text><text x="626" y="111.05" text-anchor="middle" font-size="13" fill="#ffffff">9.5</text><rect x="700" y="60.00" width="62" height="240.00" rx="8" fill="#f472b6"/><text x="731" y="326" text-anchor="middle" font-size="13" fill="#c9d6e8">bleach</text><text x="731" y="52.00" text-anchor="middle" font-size="13" fill="#ffffff">12.6</text></svg>
"###;

fn extract_ph(text: &str) -> Option<f64> {
    let idx = text.find("\"ph\"")?;
    let rest = &text[idx + 4..];
    let start = rest.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let num: String = rest[start..].chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    num.parse().ok()
}

fn run_ph(ph: f64) {
    match nucleo::analyze(ph) {
        Ok(r) => println!("{}", nucleo::report_json(&r)),
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut skip = false;
    for a in raw {
        if skip { skip = false; } else if a == "--lang" { skip = true; } else { args.push(a); }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1603 1.0.0"),
        "demo" => println!("{}", nucleo::demo_json()),
        "ph" => {
            let Some(file) = args.get(1) else {
                eprintln!("usage: ara1603 ph exemplo/ph.json"); std::process::exit(2);
            };
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("error: {e}"); std::process::exit(1);
            });
            match extract_ph(&text) {
                Some(ph) => run_ph(ph),
                None => { eprintln!("error: no \"ph\" number in {file}"); std::process::exit(1); }
            }
        }
        "grafico" => {
            if let Some(out) = args.get(1) {
                std::fs::write(out, CHART).expect("write chart");
            } else { print!("{CHART}"); }
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | ph <file.json> | grafico [out.svg] | serve | --version");
            std::process::exit(2);
        }
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1603 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            match (method, path) {
                ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE),
                ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json",
                    "{\"ok\":true,\"agente\":\"ara1603\",\"porta\":16030}"),
                ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &nucleo::demo_json()),
                ("POST", "/api/ph") => {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                    match extract_ph(body).and_then(|ph| nucleo::analyze(ph).ok()) {
                        Some(r) => respond(&mut stream, "200 OK", "application/json", &nucleo::report_json(&r)),
                        None => respond(&mut stream, "400 Bad Request", "application/json",
                            "{\"error\":\"send {\\\"ph\\\": 3.5} with pH in -1..15\"}"),
                    }
                }
                _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
            }
        });
    }
}
