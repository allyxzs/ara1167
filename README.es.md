<p align="center"><img src="assets/demo.gif" alt="ARA 1167 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1167 logo" width="120"></p>

# ARA 1167 — Diario de Cuidadores

**Sueño, cansancio, ánimo, síntomas y tareas, día a día — un diario amable para quienes cuidan, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1167/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1167 es un diario local para cuidadores: cada entrada diaria registra sueño (horas), cansancio (0–10), ánimo (0–10), síntomas anotados (conteo) y tareas hechas/total. A partir de eso calcula un bienestar diario (0–10), clasifica estable / atención / sobrecargado / agotamiento, resume la semana (medias, tareas completadas, mejor día y día más difícil), detecta la tendencia semanal y levanta alertas suaves, sin diagnóstico (sueño corto, cansancio alto, ánimo bajo, muchos síntomas, tendencia bajando, tareas acumulándose).

- Panel azul royal con las barras de bienestar como componente héroe; haz clic en una barra para ver el día
- Tendencia semanal, alertas suaves y números KPI grandes
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1167](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1167 demo
./bin/ara1167 summarize exemplo/diario.json
./bin/ara1167 grafico assets/grafico.svg
./bin/ara1167 serve   # http://127.0.0.1:11670
make check
```

La CLI también acepta `--lang en|pt|es` y `--version`.

## Demo determinista

```text
ARA 1167 — Caregiver Diary (demo, 2026-12-17)
- 2026-12-11 wellbeing  5.37 watch      sleep 6.0h fatigue 6.0 mood 5.0 symptoms 1 tasks 5/7
- 2026-12-14 wellbeing  2.20 overload   sleep 4.5h fatigue 9.0 mood 3.0 symptoms 3 tasks 4/9
- 2026-12-17 wellbeing  7.86 steady     sleep 7.5h fatigue 4.0 mood 7.0 symptoms 0 tasks 8/8
7 days · mean wellbeing 5.28 · mean sleep 6.07h · tasks 42/57 (73.7%) · trend improving (+0.64) · best 2026-12-17 · hardest 2026-12-14
gentle alerts: short_sleep, high_fatigue, many_symptoms
```

## Ejemplo de entrada

Mira [`exemplo/diario.json`](exemplo/diario.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada entrada: `date`, `sleep`, `fatigue`, `mood`, `symptoms`, `tasks_done`, `tasks_total`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1167","porta":11670}` |
| GET | `/api/demo` | resumen determinista de la semana demo |
| POST | `/api/summarize` | resume `{"entries":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

Las pruebas cubren puntuación/tendencia/alertas del núcleo, el archivo de ejemplo, el determinismo del gráfico, la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES, selector de idioma, preferencia guardada) y los tres README enlazados.

## Privacidad

Funciona solo en `127.0.0.1:11670`, sin conexión, sin telemetría, sin CDN y sin nube. Tu diario nunca sale de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Este diario solo organiza lo que anotas. **No** diagnostica nada y no sustituye a un profesional de salud. Si los síntomas preocupan, persisten o empeoran, busca atención médica sin demora. La nota de bienestar es un índice simple de organización, no una medida clínica.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
