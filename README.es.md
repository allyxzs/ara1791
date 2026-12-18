# ARA 1791 — Planificador de Entradas y Día de Partido

[English](README.md) · [Português](README.pt-BR.md) · Español

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Sal a tiempo, entra tranquilo, cuida el presupuesto.**

## Qué hace

Evalúa cada forma de llegar al estadio por tiempo, costo, margen de llegada y comodidad, sumando minutos y dinero para elegir ruta y margen antes del inicio.

Input JSON: `{"items":[{"name":"...", `minutes`, `cost`, `buffer_min`, `comfort`}]}` — see `exemplo/exemplo.json`.
Interface: turnstile ticket stub, dark premium dashboard, accent `#38bdf8`. Trilingual EN/PT/ES
(selector + saved preference, English by default).

## Resultado de la demo (datos fijos sin conexión, 2026-12-18)

| Elemento | Nota | Veredicto |
|---|---:|---|
| Bike + park | 69.25 | Workable, watch the clock |
| Metro + walk | 66.83 | Workable, watch the clock |
| Taxi to Gate C | 65.50 | Workable, watch the clock |
| Bus direct | 56.83 | Workable, watch the clock |

Average **64.60** · best **Bike + park** · totals `{"minutes": 200.0, "cost": 70.0, "buffer_min": 130.0, "comfort": 27.0}`

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make check
./bin/ara1791 demo
./bin/ara1791 plan exemplo/exemplo.json
./bin/ara1791 grafico assets/grafico.svg
./bin/ara1791 serve   # http://127.0.0.1:17910
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1791","porta":17910}`
- `GET /api/demo`
- `POST /api/plan` with the JSON above

## Pruebas

`make check` — unit/integration tests (including EN/PT/ES dictionary parity and the
three READMEs), deterministic `grafico.svg` diff, demo and the example command.

## Privacidad

Local-first: binds only `127.0.0.1:17910`, standard library only, zero
dependencies, no CDN, no telemetry, no external network.

## Límites honestos

Estimates only: traffic, queues and gate rules change on the day. Check the club and transport operator notices; prices are whatever you type in, in your own currency.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
