
use ara975::exoplaneta::{analisar, imprimir, Entrada};
use ara975::grafico::grafico_svg;
use ara975::web::{servir, PORTA};
const AJUDA: &str = "ARA 975 — Exoplanetas (telescópio e curva de luz)\nMundos distantes detectados e caracterizados pelo método do trânsito.\nSIMULAÇÃO ROTULADA: curva procedural, estrela/planeta fictícios.\n\nUso:\n  ./bin/ara975 demo                     estrela fictícia da demo\n  ./bin/ara975 analisar exemplo/estrela.json\n  ./bin/ara975 grafico [arquivo]        curva de luz SVG (padrão: stdout)\n  ./bin/ara975 serve [--porta N]        observatório em 127.0.0.1:9750\n  ./bin/ara975 --version | --help\n";
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(m) = executar(&args) { eprintln!("erro: {}", m); std::process::exit(1); }
}
fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") | Some("ajuda") => { print!("{}", AJUDA); Ok(()) }
        Some("--version") | Some("version") => { println!("ara975 1.0.0"); Ok(()) }
        Some("demo") => { let e = Entrada::default(); let r = analisar(&e)?; imprimir(&e, &r); Ok(()) }
        Some("analisar") => {
            let caminho = args.get(1).ok_or("uso: analisar arquivo.json")?;
            let texto = std::fs::read_to_string(caminho).map_err(|e| e.to_string())?;
            let e = Entrada::de_json(&texto)?; let r = analisar(&e)?; imprimir(&e, &r); Ok(())
        }
        Some("grafico") => { let svg = grafico_svg(); match args.get(1) { Some(p) => std::fs::write(p, svg).map_err(|e| e.to_string()), None => { print!("{}", svg); Ok(()) } } }
        Some("serve") => {
            let mut porta = PORTA; let mut i = 1;
            while i < args.len() { if args[i] == "--porta" && i + 1 < args.len() { porta = args[i+1].parse().map_err(|_| format!("porta inválida: {}", args[i+1]))?; i += 2; } else { return Err(format!("argumento desconhecido: {}", args[i])); } }
            servir(porta).map_err(|e| e.to_string())
        }
        Some(outro) => Err(format!("comando desconhecido: {} (tente --help)", outro)),
    }
}
