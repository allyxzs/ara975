
use crate::exoplaneta::{analisar, resultado_json, Entrada};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORTA: u16 = 9750;
pub const PAGINA: &str = include_str!("pagina.html");
pub fn processar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"ara975\",\"nome\":\"Exoplanetas\",\"porta\":{},\"simulacao\":true}}", PORTA)),
        ("GET", "/api/demo") => { let e = Entrada::default(); match analisar(&e) { Ok(r) => (200, "application/json; charset=utf-8", resultado_json(&e, &r)), Err(m) => erro(500, &m) } }
        ("POST", "/api/analisar") => { match Entrada::de_json(corpo).and_then(|e| analisar(&e).map(|r| (e, r))) {
            Ok((e, r)) => (200, "application/json; charset=utf-8", resultado_json(&e, &r)), Err(m) => erro(400, &m) } }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/analisar") => erro(405, "método não permitido"),
        _ => erro(404, "rota desconhecida"),
    }
}
fn erro(status: u16, msg: &str) -> (u16, &'static str, String) {
    (status, "application/json; charset=utf-8", format!("{{\"erro\":\"{}\"}}", crate::json::escapar(msg)))
}
pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 975 — observatório em http://127.0.0.1:{} (só nesta máquina)", porta);
    println!("Simulação rotulada: curva de luz fictícia, sem dados reais.");
    for fluxo in ouvinte.incoming() {
        if let Ok(mut s) = fluxo {
            let mut buf = [0u8; 16384];
            if let Ok(n) = s.read(&mut buf) {
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let mut partes = req.splitn(2, "\r\n\r\n");
                let cab = partes.next().unwrap_or(""); let corpo = partes.next().unwrap_or("");
                let mut it = cab.split_whitespace();
                let metodo = it.next().unwrap_or("GET"); let caminho = it.next().unwrap_or("/").split('?').next().unwrap_or("/");
                let (status, tipo, corpo_resp) = processar(metodo, caminho, corpo);
                let resp = format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
                    status, if status==200 {"OK"} else {"Erro"}, tipo, corpo_resp.len(), corpo_resp);
                let _ = s.write_all(resp.as_bytes());
            }
        }
    }
    Ok(())
}
