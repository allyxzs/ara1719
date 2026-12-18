// main.rs — CLI: demo | assess <file.json> | grafico [out.svg] | serve | --version
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::exit;

use ara1719::grafico::grafico_svg;
use ara1719::nucleo::{assess, demo_result, to_json};
use ara1719::web::{route, PORTA_PADRAO};

fn serve(port: u16) {
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind 127.0.0.1");
    println!("ARA 1719 Injury Prevention Checklist at http://127.0.0.1:{}/(Ctrl+C to stop)", port);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 16384];
            let read = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..read]).to_string();
            let mut parts = req.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("");
            let mut line = head.split_whitespace();
            let method = line.next().unwrap_or("GET");
            let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let (status, ctype, resp) = route(method, path, body);
            let reason = if status == 200 { "OK" } else if status == 400 { "Bad Request" } else { "Not Found" };
            let out = format!(
                "HTTP/1.1 {} {}\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                status, reason, ctype, resp.len(), resp
            );
            let _ = s.write_all(out.as_bytes());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1719 1.0.0"),
            "demo" => println!("{}", to_json(&demo_result())),
            "assess" => {
                let file = args.get(1).ok_or("usage: ara1719 assess <file.json>")?;
                let body = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                println!("{}", to_json(&assess(&body)?));
            }
            "grafico" => {
                let svg = grafico_svg();
                if let Some(out) = args.get(1) {
                    std::fs::write(out, svg).map_err(|e| e.to_string())?;
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => {
                let port = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(PORTA_PADRAO);
                serve(port);
            }
            _ => {
                eprintln!("usage: ara1719 demo | assess <file.json> | grafico | serve | --version");
                exit(2);
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("error: {}", e);
        exit(1);
    }
}
