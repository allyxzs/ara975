<p align="center"><img src="assets/demo.gif" alt="ARA 975 em ação (animação)" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 975" width="120"></p>

# ARA 975 — Exoplanetas

**Mundos distantes detectados e caracterizados — pelo mergulho da luz.**

Um observatório de brinquedo em Rust (só stdlib, zero crates): gera uma **curva de luz simulada** de uma estrela fictícia com um planeta fictício em trânsito, mede a **profundidade** do mergulho `(Rp/Rs)²`, **detecta o período por dobra de fase** (busca tipo BLS simplificada, sem saber a resposta de antemão) e situa a órbita numa **zona habitável de brinquedo** com temperatura de equilíbrio estimada. A interface é um telescópio apontado para o céu estrelado, com o planeta cruzando a estrela e a curva desenhada ao vivo; controles de raio, período e ruído mostram quando o sinal some no ruído.

> ⚠ **Simulação rotulada:** estrela, planeta e curva são fictícios/procedurais com semente fixa. Não é observação real, não usa dados de telescópio e não descobre planeta de verdade — é o método do trânsito em miniatura, para aprender.

## Exemplo conferido (saída real da demo)

```console
$ ./bin/ara975 demo
ARA 975 — Exoplanetas (telescópio e curva de luz)
SIMULAÇÃO ROTULADA: estrela/planeta fictícios, curva procedural com semente fixa.
Não é observação real e não descobre planeta de verdade — é o método do trânsito em miniatura.

Estrela fictícia: 1.00 R☉, 1.00 M☉, 1.00 L☉ | planeta: 2.40 R⊕, período 12.70 d, trânsito 3.8 h
Profundidade teórica do trânsito: 484 ppm (0.048% da luz)
Curva: 951 medidas em 38 dias, ruído ±180 ppm, 2 trânsitos esperados
Dobra de fase (BLS de brinquedo): período detectado 12.70 d, profundidade 449 ppm, SNR 20.0
Órbita (Kepler): 0.107 UA | Teq de brinquedo: 852 K
Zona habitável de brinquedo: 0.95–1.37 UA → planeta NÃO está nela
Veredito: candidato forte na simulação: dobra de fase achou período de 12.70 d com SNR 20.0 (limiar de brinquedo: 7)
```

<p align="center"><img src="assets/print.png" alt="Interface do ARA 975" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico gerado pelo próprio código" width="820"></p>

## Como rodar

```sh
./bin/ara975 demo                            # estrela fictícia da demo
./bin/ara975 analisar exemplo/estrela.json   # sua estrela fictícia (JSON)
./bin/ara975 grafico assets/grafico.svg      # curva de luz SVG determinística
./bin/ara975 serve                           # observatório em http://127.0.0.1:9750
```

Requer Rust/cargo. O lançador compila em release na primeira chamada; nenhuma crate é baixada.

## API local (JSON)

- `GET /api/health` → `{"ok":true,"agente":"ara975","porta":9750,...}`
- `GET /api/demo` → análise da demo com a curva de luz
- `POST /api/analisar` → corpo JSON como `exemplo/estrela.json` (campos omitidos usam a demo)

## Testes

```sh
make check   # testes + gráfico byte a byte + demo + exemplo
```

## Privacidade

Local e privado: servidor só em `127.0.0.1:9750`, sem rede externa, sem CDN, sem telemetria, zero dependências (só biblioteca padrão). Nada sai da sua máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
