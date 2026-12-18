# ARA 1791 — Planejador de Ingresso e Dia de Jogo

[English](README.md) · Português · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Saia na hora, entre tranquilo, fique no orçamento.**

## O que faz

Avalia cada forma de chegar ao estádio por tempo, custo, margem de chegada e conforto, somando minutos e dinheiro para escolher rota e margem antes do apito inicial.

Input JSON: `{"items":[{"name":"...", `minutes`, `cost`, `buffer_min`, `comfort`}]}` — see `exemplo/exemplo.json`.
Interface: turnstile ticket stub, dark premium dashboard, accent `#38bdf8`. Trilingual EN/PT/ES
(selector + saved preference, English by default).

## Resultado da demo (dados fixos offline, 2026-12-18)

| Item | Nota | Veredito |
|---|---:|---|
| Bike + park | 69.25 | Workable, watch the clock |
| Metro + walk | 66.83 | Workable, watch the clock |
| Taxi to Gate C | 65.50 | Workable, watch the clock |
| Bus direct | 56.83 | Workable, watch the clock |

Average **64.60** · best **Bike + park** · totals `{"minutes": 200.0, "cost": 70.0, "buffer_min": 130.0, "comfort": 27.0}`

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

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

## Testes

`make check` — unit/integration tests (including EN/PT/ES dictionary parity and the
three READMEs), deterministic `grafico.svg` diff, demo and the example command.

## Privacidade

Local-first: binds only `127.0.0.1:17910`, standard library only, zero
dependencies, no CDN, no telemetry, no external network.

## Limites honestos

Estimates only: traffic, queues and gate rules change on the day. Check the club and transport operator notices; prices are whatever you type in, in your own currency.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
