<p align="center"><img src="assets/demo.gif" alt="ARA 1167 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1167 logo" width="120"></p>

# ARA 1167 — Diário de Cuidadores

**Sono, cansaço, humor, sintomas e tarefas, dia a dia — um diário gentil para quem cuida, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1167/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1167 é um diário local para cuidadores: cada entrada diária registra sono (horas), cansaço (0–10), humor (0–10), sintomas anotados (contagem) e tarefas feitas/total. A partir disso, calcula um bem-estar diário (0–10), classifica estável / atenção / sobrecarregado / esgotamento, resume a semana (médias, tarefas concluídas, melhor dia e dia mais difícil), detecta a tendência da semana e levanta alertas suaves, sem diagnóstico (sono curto, cansaço alto, humor baixo, muitos sintomas, tendência caindo, tarefas acumulando).

- Dashboard azul royal com as barras de bem-estar como componente-herói; clique numa barra para ver o dia
- Tendência da semana, alertas suaves e números grandes de KPI
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1167](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1167 demo
./bin/ara1167 summarize exemplo/diario.json
./bin/ara1167 grafico assets/grafico.svg
./bin/ara1167 serve   # http://127.0.0.1:11670
make check
```

A CLI também aceita `--lang en|pt|es` e `--version`.

## Demo determinística

```text
ARA 1167 — Caregiver Diary (demo, 2026-12-17)
- 2026-12-11 wellbeing  5.37 watch      sleep 6.0h fatigue 6.0 mood 5.0 symptoms 1 tasks 5/7
- 2026-12-14 wellbeing  2.20 overload   sleep 4.5h fatigue 9.0 mood 3.0 symptoms 3 tasks 4/9
- 2026-12-17 wellbeing  7.86 steady     sleep 7.5h fatigue 4.0 mood 7.0 symptoms 0 tasks 8/8
7 days · mean wellbeing 5.28 · mean sleep 6.07h · tasks 42/57 (73.7%) · trend improving (+0.64) · best 2026-12-17 · hardest 2026-12-14
gentle alerts: short_sleep, high_fatigue, many_symptoms
```

## Exemplo de entrada

Veja [`exemplo/diario.json`](exemplo/diario.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada entrada: `date`, `sleep`, `fatigue`, `mood`, `symptoms`, `tasks_done`, `tasks_total`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1167","porta":11670}` |
| GET | `/api/demo` | resumo determinístico da semana demo |
| POST | `/api/summarize` | resume `{"entries":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

Os testes cobrem pontuação/tendência/alertas do núcleo, o arquivo de exemplo, o determinismo do gráfico, a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES, seletor de idioma, preferência salva) e os três READMEs linkados.

## Privacidade

Roda só em `127.0.0.1:11670`, offline, sem telemetria, sem CDN e sem nuvem. Seu diário nunca sai da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Este diário só organiza o que você anota. Ele **não** diagnostica nada e não substitui um profissional de saúde. Se os sintomas preocuparem, persistirem ou piorarem, procure atendimento médico sem demora. A nota de bem-estar é um índice simples de organização, não uma medida clínica.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
