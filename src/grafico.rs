use crate::exoplaneta::{analisar, Entrada};
/// Curva de luz SVG determinística gerada pelo próprio código.
pub fn grafico_svg() -> String {
    let e = Entrada::default();
    let r = analisar(&e).expect("demo válida");
    let (w, h, ml, mr, mt, mb) = (960.0, 460.0, 80.0, 30.0, 56.0, 56.0);
    let (mut minf, mut maxf) = (f64::MAX, f64::MIN);
    for p in &r.curva { minf = minf.min(p.fluxo_ppm); maxf = maxf.max(p.fluxo_ppm); }
    let folga = (maxf - minf) * 0.12 + 10.0; minf -= folga; maxf += folga;
    let x = |t: f64| ml + t / e.dias_observados * (w - ml - mr);
    let y = |f: f64| mt + (maxf - f) / (maxf - minf) * (h - mt - mb);
    let mut s = String::new();
    s.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.0} {:.0}\">\n", w, h, w, h));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0b1026\"/>\n");
    // estrelas decorativas determinísticas
    let mut seed = 975u64;
    for _ in 0..70 { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1); let sx = (seed >> 33) as f64 / 2147483648.0 * w; seed = seed.wrapping_mul(2862933555777941757).wrapping_add(1); let sy = (seed >> 33) as f64 / 2147483648.0 * h; s.push_str(&format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"1.3\" fill=\"#cdd7ff\" opacity=\"0.7\"/>\n", sx, sy)); }
    s.push_str(&format!("<text x=\"{:.0}\" y=\"34\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#f3e9c8\">ARA 975 — curva de luz simulada (trânsito exoplanetário)</text>\n", ml));
    s.push_str(&format!("<rect x=\"{:.0}\" y=\"{:.0}\" width=\"{:.0}\" height=\"{:.0}\" fill=\"#111a3d\" stroke=\"#3a4a8a\"/>\n", ml, mt, w - ml - mr, h - mt - mb));
    // marcas de trânsito esperado
    let mut t = e.periodo_dias / 2.0;
    while t < e.dias_observados { s.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.0}\" x2=\"{:.1}\" y2=\"{:.0}\" stroke=\"#e8b34b\" stroke-dasharray=\"4 4\" opacity=\"0.55\"/>\n", x(t), mt, x(t), h - mb)); t += e.periodo_dias; }
    let pts: Vec<String> = r.curva.iter().map(|p| format!("{:.1},{:.1}", x(p.tempo_dias), y(p.fluxo_ppm))).collect();
    s.push_str(&format!("<polyline fill=\"none\" stroke=\"#7fd4ff\" stroke-width=\"1.6\" points=\"{}\"/>\n", pts.join(" ")));
    s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"14\" fill=\"#cdd7ff\">tempo (dias) — linhas douradas: trânsitos esperados a cada {:.1} d</text>\n", ml, h - 18.0, e.periodo_dias));
    s.push_str(&format!("<text x=\"14\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"14\" fill=\"#cdd7ff\" transform=\"rotate(-90 14 {:.0})\">fluxo (ppm)</text>\n", h / 2.0, h / 2.0));
    s.push_str(&format!("<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"15\" fill=\"#f3e9c8\">profundidade {:.0} ppm · período detectado {:.2} d · SNR {:.1} · simulação rotulada</text>\n", ml, mt + 24.0, r.profundidade_ppm, r.periodo_detectado_dias, r.snr));
    s.push_str("</svg>\n"); s
}
