
use ara975::exoplaneta::{analisar, gerar_curva, profundidade_ppm, Entrada};
use ara975::grafico::grafico_svg;
use ara975::web::processar;
#[test] fn profundidade_planeta_terrestre() {
    let mut e = Entrada::default(); e.raio_planeta_terrestre = 1.0;
    let p = profundidade_ppm(&e); assert!((p - 84.1).abs() < 1.0, "Terra/Sol ~84 ppm, veio {}", p);
}
#[test] fn profundidade_cresce_com_raio_ao_quadrado() {
    let mut a = Entrada::default(); let mut b = a.clone(); b.raio_planeta_terrestre *= 2.0;
    assert!((profundidade_ppm(&b) / profundidade_ppm(&a) - 4.0).abs() < 1e-9); let _ = &mut a;
}
#[test] fn curva_deterministica_e_com_mergulho() {
    let e = Entrada::default(); let c1 = gerar_curva(&e); let c2 = gerar_curva(&e);
    assert_eq!(c1.len(), c2.len()); assert_eq!(c1[100].fluxo_ppm, c2[100].fluxo_ppm);
    let min = c1.iter().map(|p| p.fluxo_ppm).fold(f64::MAX, f64::min);
    assert!(min < 1_000_000.0 - profundidade_ppm(&e) * 0.7);
}
#[test] fn dobra_de_fase_recupera_periodo_da_demo() {
    let e = Entrada::default(); let r = analisar(&e).unwrap();
    assert!((r.periodo_detectado_dias - e.periodo_dias).abs() < 0.6, "detectado {}", r.periodo_detectado_dias);
    assert!(r.snr >= 7.0, "SNR {}", r.snr); assert_eq!(r.transitos_esperados, 2);
}
#[test] fn zona_habitavel_e_teq() {
    let mut e = Entrada::default(); e.periodo_dias = 365.25; e.dias_observados = 800.0; e.ruido_ppm = 50.0;
    let r = analisar(&e).unwrap();
    assert!((r.distancia_ua - 1.0).abs() < 0.01); assert!(r.na_zona_habitavel);
    assert!((r.temp_equilibrio_k - 278.0).abs() < 2.0);
}
#[test] fn validacao_recusa_entrada_ruim() {
    let mut e = Entrada::default(); e.periodo_dias = -1.0; assert!(analisar(&e).is_err());
    assert!(Entrada::de_json("{\"periodo_dias\":0}").is_err());
    assert!(Entrada::de_json("{}").is_ok());
}
#[test] fn grafico_deterministico() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("simulada")); }
#[test] fn servidor_health_demo_post_pagina() {
    let (s, _, b) = processar("GET", "/api/health", ""); assert_eq!(s, 200);
    assert!(b.contains("\"ok\":true") && b.contains("\"ara975\"") && b.contains("9750"));
    let (s, _, b) = processar("GET", "/api/demo", ""); assert_eq!(s, 200); assert!(b.contains("simulacao"));
    let (s, _, b) = processar("POST", "/api/analisar", "{\"raio_planeta_terrestre\":4}"); assert_eq!(s, 200); assert!(b.contains("profundidade_ppm"));
    let (s, _, _) = processar("POST", "/api/analisar", "{\"periodo_dias\":-2}"); assert_eq!(s, 400);
    let (s, t, b) = processar("GET", "/", ""); assert_eq!(s, 200); assert!(t.contains("html")); assert!(b.contains("Exoplanetas"));
    assert_eq!(processar("GET", "/nada", "").0, 404);
    assert_eq!(processar("DELETE", "/api/demo", "").0, 405);
}
