# ARA 1615 · Laboratório de Atrito e Planos Inclinados

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1615 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1615 logo" width="96" align="left">

**O bloco desliza? Aderência estática contra a puxada rampa abaixo.**

Laboratório de Atrito e Planos Inclinados is a local, private Rust agent (ramp block diagram, accent #f472b6). Interface trilíngue: inglês padrão, português e espanhol no seletor visível EN/PT/ES, preferência salva em `localStorage`.
Everything runs on your machine: no account, no telemetry, no external
network, zero dependencies (standard library only), server bound to
`127.0.0.1:16150`.

<br clear="left">

![Interface](assets/print.png)

## O que faz

Entradas:
- `massKg` — Massa do bloco (kg), demo 10, range 0.001–10000
- `angleDeg` — Ângulo da rampa (°), demo 30, range 0–89
- `muStatic` — Coeficiente estático (μs), demo 0.6, range 0–5
- `muKinetic` — Coeficiente cinético (μk), demo 0.4, range 0–5

Saídas:
- `normal` — Força normal (N)
- `downslope` — Puxada rampa abaixo (N)
- `maxStatic` — Atrito estático máximo (N)
- `kinetic` — Atrito cinético (N)
- `acceleration` — Aceleração se deslizar (m/s²)

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1615 demo
ARA 1615 Friction and Inclines Lab — demo (2026-12-18)
  normal = 84.9571 N
  downslope = 49.0500 N
  maxStatic = 50.9743 N
  kinetic = 33.9828 N
  acceleration = 0.0000 m/s²
```

## Como rodar

```console
./bin/ara1615 demo
./bin/ara1615 calculate exemplo/input.json
./bin/ara1615 grafico assets/grafico.svg
./bin/ara1615 serve   # http://127.0.0.1:16150
./bin/ara1615 --version
```

`--lang en|pt|es` is accepted on the CLI demo heading.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1615","porta":16150}`
- `GET /api/demo` → demo input and values
- `POST /api/calculate` with the JSON inputs above → `{"values":[...]}`

## Testes

```console
make check
```

Tests cover the physics core against known values, input validation,
the trilingual page (same i18n key set in EN/PT/ES, selector and saved
preference), the three linked READMEs, and the deterministic chart diff.

## Privacidade

Local-first: inputs never leave the machine, the server listens only on
`127.0.0.1:16150`, and there are no external requests, CDNs or telemetry.

## Limites honestos

Atrito de Coulomb com coeficientes constantes; superfícies reais variam com poeira, umidade e desgaste. Educational model, not a substitute for professional
measurement, engineering sign-off or official guidance.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
