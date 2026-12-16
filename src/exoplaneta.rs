//! Núcleo do ARA 975 — Exoplanetas.
//! SIMULAÇÃO ROTULADA: estrela e planeta fictícios, curva de luz procedural
//! com ruído determinístico (semente fixa). Não é observação real, não usa
//! dados de telescópio e não descobre planeta nenhum de verdade. Serve para
//! aprender o método do trânsito: profundidade, período por dobra de fase
//! (busca tipo BLS simplificada) e zona habitável de brinquedo.

#[derive(Clone, Debug)]
pub struct Entrada {
    pub raio_estrela_solar: f64,
    pub massa_estrela_solar: f64,
    pub luminosidade_solar: f64,
    pub raio_planeta_terrestre: f64,
    pub periodo_dias: f64,
    pub duracao_transito_horas: f64,
    pub ruido_ppm: f64,
    pub dias_observados: f64,
}
impl Default for Entrada {
    fn default() -> Self {
        Entrada { raio_estrela_solar: 1.0, massa_estrela_solar: 1.0, luminosidade_solar: 1.0,
            raio_planeta_terrestre: 2.4, periodo_dias: 12.7, duracao_transito_horas: 3.8,
            ruido_ppm: 180.0, dias_observados: 38.0 }
    }
}
impl Entrada {
    pub fn validar(&self) -> Result<(), String> {
        let campos = [("raio_estrela_solar", self.raio_estrela_solar), ("massa_estrela_solar", self.massa_estrela_solar),
            ("luminosidade_solar", self.luminosidade_solar), ("raio_planeta_terrestre", self.raio_planeta_terrestre),
            ("periodo_dias", self.periodo_dias), ("duracao_transito_horas", self.duracao_transito_horas),
            ("dias_observados", self.dias_observados)];
        for (n, v) in campos { if !v.is_finite() || v <= 0.0 { return Err(format!("campo {} deve ser positivo", n)); } }
        if self.ruido_ppm < 0.0 || !self.ruido_ppm.is_finite() { return Err("ruido_ppm não pode ser negativo".into()); }
        if self.duracao_transito_horas >= self.periodo_dias * 24.0 { return Err("duração do trânsito deve ser menor que o período".into()); }
        if self.dias_observados < self.periodo_dias { return Err("observe pelo menos um período inteiro".into()); }
        Ok(())
    }
    pub fn de_json(texto: &str) -> Result<Entrada, String> {
        let d = Entrada::default();
        let e = Entrada {
            raio_estrela_solar: crate::json::numero(texto, "raio_estrela_solar").unwrap_or(d.raio_estrela_solar),
            massa_estrela_solar: crate::json::numero(texto, "massa_estrela_solar").unwrap_or(d.massa_estrela_solar),
            luminosidade_solar: crate::json::numero(texto, "luminosidade_solar").unwrap_or(d.luminosidade_solar),
            raio_planeta_terrestre: crate::json::numero(texto, "raio_planeta_terrestre").unwrap_or(d.raio_planeta_terrestre),
            periodo_dias: crate::json::numero(texto, "periodo_dias").unwrap_or(d.periodo_dias),
            duracao_transito_horas: crate::json::numero(texto, "duracao_transito_horas").unwrap_or(d.duracao_transito_horas),
            ruido_ppm: crate::json::numero(texto, "ruido_ppm").unwrap_or(d.ruido_ppm),
            dias_observados: crate::json::numero(texto, "dias_observados").unwrap_or(d.dias_observados),
        };
        e.validar()?; Ok(e)
    }
}

#[derive(Clone, Debug)]
pub struct Ponto { pub tempo_dias: f64, pub fluxo_ppm: f64 }
#[derive(Clone, Debug)]
pub struct Resultado {
    pub profundidade_ppm: f64,
    pub periodo_detectado_dias: f64,
    pub profundidade_detectada_ppm: f64,
    pub snr: f64,
    pub transitos_esperados: u32,
    pub distancia_ua: f64,
    pub temp_equilibrio_k: f64,
    pub zona_interna_ua: f64,
    pub zona_externa_ua: f64,
    pub na_zona_habitavel: bool,
    pub veredito: String,
    pub curva: Vec<Ponto>,
}

/// Profundidade do trânsito: (Rp/Rs)^2. 1 raio solar = 109,076 raios terrestres.
pub fn profundidade_ppm(e: &Entrada) -> f64 {
    let razao = e.raio_planeta_terrestre / (e.raio_estrela_solar * 109.076);
    razao * razao * 1_000_000.0
}

/// Gerador pseudoaleatório determinístico (LCG) — mesma curva sempre.
struct Lcg(u64);
impl Lcg { fn proximo(&mut self) -> f64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 33) as f64) / (1u64 << 31) as f64 } }

pub fn gerar_curva(e: &Entrada) -> Vec<Ponto> {
    let prof = profundidade_ppm(e);
    let passo = 0.04; // ~58 min entre medidas
    let n = (e.dias_observados / passo) as usize;
    let mut rng = Lcg(0x9750_2026);
    let meia = e.duracao_transito_horas / 24.0 / 2.0;
    (0..=n).map(|i| {
        let t = i as f64 * passo;
        // trânsito centrado em t = período/2, 3período/2, ...
        let fase = ((t - e.periodo_dias / 2.0) % e.periodo_dias + e.periodo_dias) % e.periodo_dias;
        let dist = fase.min(e.periodo_dias - fase);
        // borda suave (ingresso/egresso) de 20% da meia-duração
        let mergulho = if dist < meia * 0.8 { prof } else if dist < meia { prof * (meia - dist) / (meia * 0.2) } else { 0.0 };
        let ruido = (rng.proximo() + rng.proximo() + rng.proximo() - 1.5) / 1.5 * e.ruido_ppm;
        Ponto { tempo_dias: t, fluxo_ppm: 1_000_000.0 - mergulho + ruido }
    }).collect()
}

/// Busca de período por dobra de fase (BLS de brinquedo): para cada período
/// candidato, dobra a curva e procura a janela de fase mais funda.
pub fn detectar_periodo(curva: &[Ponto], duracao_horas: f64) -> (f64, f64, f64) {
    let media: f64 = curva.iter().map(|p| p.fluxo_ppm).sum::<f64>() / curva.len() as f64;
    let desvio: f64 = (curva.iter().map(|pt| (pt.fluxo_ppm - media).powi(2)).sum::<f64>() / curva.len() as f64).sqrt();
    let mut melhor = (0.0f64, 0.0f64, 0.0f64); // período, profundidade, snr
    let mut p = 2.0;
    while p <= 30.0 {
        let largura = (duracao_horas / 24.0) / p; // fração de fase em trânsito
        for centro_i in 0..40 {
            let centro = centro_i as f64 / 40.0;
            let (mut soma_in, mut n_in, mut soma_out, mut n_out) = (0.0, 0usize, 0.0, 0usize);
            for pt in curva {
                let fase = (pt.tempo_dias / p).fract();
                let mut d = (fase - centro).abs(); if d > 0.5 { d = 1.0 - d; }
                if d < largura / 2.0 { soma_in += pt.fluxo_ppm; n_in += 1; } else { soma_out += pt.fluxo_ppm; n_out += 1; }
            }
            if n_in >= 3 && n_out > 10 {
                let prof = soma_out / n_out as f64 - soma_in / n_in as f64;
                let snr = if desvio > 0.0 { prof / (desvio / (n_in as f64).sqrt()) } else { 0.0 };
                if snr > melhor.2 && prof > 0.0 { melhor = (p, prof, snr); }
            }
        }
        p += 0.05;
    }
    melhor
}

pub fn analisar(e: &Entrada) -> Result<Resultado, String> {
    e.validar()?;
    let curva = gerar_curva(e);
    let (periodo_det, prof_det, snr) = detectar_periodo(&curva, e.duracao_transito_horas);
    // Kepler: a^3 = M * P^2 (UA, massas solares, anos)
    let anos = e.periodo_dias / 365.25;
    let distancia = (e.massa_estrela_solar * anos * anos).cbrt();
    // Temperatura de equilíbrio de brinquedo (albedo 0,3): Teq ~ 278 * L^1/4 / sqrt(a)
    let teq = 278.0 * e.luminosidade_solar.powf(0.25) / distancia.sqrt();
    let zona_interna = (e.luminosidade_solar / 1.1).sqrt();
    let zona_externa = (e.luminosidade_solar / 0.53).sqrt();
    let na_zona = distancia >= zona_interna && distancia <= zona_externa;
    let veredito = if snr >= 7.0 {
        format!("candidato forte na simulação: dobra de fase achou período de {:.2} d com SNR {:.1} (limiar de brinquedo: 7)", periodo_det, snr)
    } else if snr >= 4.0 {
        format!("sinal marginal na simulação: SNR {:.1}; observe mais dias ou reduza o ruído", snr)
    } else {
        format!("sem detecção convincente na simulação: SNR {:.1}; trânsito raso demais para este ruído", snr)
    };
    Ok(Resultado {
        profundidade_ppm: profundidade_ppm(e), periodo_detectado_dias: periodo_det,
        profundidade_detectada_ppm: prof_det, snr,
        transitos_esperados: (e.dias_observados / e.periodo_dias).floor() as u32,
        distancia_ua: distancia, temp_equilibrio_k: teq, zona_interna_ua: zona_interna,
        zona_externa_ua: zona_externa, na_zona_habitavel: na_zona, veredito, curva,
    })
}

pub fn resultado_json(e: &Entrada, r: &Resultado) -> String {
    let pontos: Vec<String> = r.curva.iter().step_by(3).map(|p| format!("[{:.3},{:.1}]", p.tempo_dias, p.fluxo_ppm)).collect();
    format!("{{\"simulacao\":true,\"aviso\":\"curva de luz simulada e rotulada; estrela e planeta fictícios, sem dados reais de telescópio\",\"profundidade_ppm\":{:.1},\"periodo_real_dias\":{:.3},\"periodo_detectado_dias\":{:.3},\"profundidade_detectada_ppm\":{:.1},\"snr\":{:.2},\"transitos_esperados\":{},\"distancia_ua\":{:.4},\"temp_equilibrio_k\":{:.1},\"zona_habitavel_ua\":[{:.3},{:.3}],\"na_zona_habitavel\":{},\"veredito\":\"{}\",\"curva\":[{}]}}",
        r.profundidade_ppm, e.periodo_dias, r.periodo_detectado_dias, r.profundidade_detectada_ppm, r.snr,
        r.transitos_esperados, r.distancia_ua, r.temp_equilibrio_k, r.zona_interna_ua, r.zona_externa_ua,
        r.na_zona_habitavel, crate::json::escapar(&r.veredito), pontos.join(","))
}

pub fn imprimir(e: &Entrada, r: &Resultado) {
    println!("ARA 975 — Exoplanetas (telescópio e curva de luz)");
    println!("SIMULAÇÃO ROTULADA: estrela/planeta fictícios, curva procedural com semente fixa.");
    println!("Não é observação real e não descobre planeta de verdade — é o método do trânsito em miniatura.");
    println!();
    println!("Estrela fictícia: {:.2} R☉, {:.2} M☉, {:.2} L☉ | planeta: {:.2} R⊕, período {:.2} d, trânsito {:.1} h",
        e.raio_estrela_solar, e.massa_estrela_solar, e.luminosidade_solar, e.raio_planeta_terrestre, e.periodo_dias, e.duracao_transito_horas);
    println!("Profundidade teórica do trânsito: {:.0} ppm ({:.3}% da luz)", r.profundidade_ppm, r.profundidade_ppm / 10_000.0);
    println!("Curva: {} medidas em {:.0} dias, ruído ±{:.0} ppm, {} trânsitos esperados", r.curva.len(), e.dias_observados, e.ruido_ppm, r.transitos_esperados);
    println!("Dobra de fase (BLS de brinquedo): período detectado {:.2} d, profundidade {:.0} ppm, SNR {:.1}",
        r.periodo_detectado_dias, r.profundidade_detectada_ppm, r.snr);
    println!("Órbita (Kepler): {:.3} UA | Teq de brinquedo: {:.0} K", r.distancia_ua, r.temp_equilibrio_k);
    println!("Zona habitável de brinquedo: {:.2}–{:.2} UA → planeta {} nela", r.zona_interna_ua, r.zona_externa_ua,
        if r.na_zona_habitavel { "ESTÁ" } else { "NÃO está" });
    println!("Veredito: {}", r.veredito);
}
