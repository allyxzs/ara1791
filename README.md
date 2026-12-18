# ARA 1791 — Ticket and Matchday Planner

English · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Leave on time, enter calm, stay on budget.**

## What it does

Scores each way of getting to the stadium by travel time, cost, arrival buffer and comfort, then totals minutes and money so you can pick a route and a leave-by buffer before kickoff.

Input JSON: `{"items":[{"name":"...", `minutes`, `cost`, `buffer_min`, `comfort`}]}` — see `exemplo/exemplo.json`.
Interface: turnstile ticket stub, dark premium dashboard, accent `#38bdf8`. Trilingual EN/PT/ES
(selector + saved preference, English by default).

## Demo result (fixed offline data, 2026-12-18)

| Item | Score | Verdict |
|---|---:|---|
| Bike + park | 69.25 | Workable, watch the clock |
| Metro + walk | 66.83 | Workable, watch the clock |
| Taxi to Gate C | 65.50 | Workable, watch the clock |
| Bus direct | 56.83 | Workable, watch the clock |

Average **64.60** · best **Bike + park** · totals `{"minutes": 200.0, "cost": 70.0, "buffer_min": 130.0, "comfort": 27.0}`

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Run it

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

## Tests

`make check` — unit/integration tests (including EN/PT/ES dictionary parity and the
three READMEs), deterministic `grafico.svg` diff, demo and the example command.

## Privacy

Local-first: binds only `127.0.0.1:17910`, standard library only, zero
dependencies, no CDN, no telemetry, no external network.

## Honest limits

Estimates only: traffic, queues and gate rules change on the day. Check the club and transport operator notices; prices are whatever you type in, in your own currency.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
