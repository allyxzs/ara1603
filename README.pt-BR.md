# ARA 1603 — pH Scale Notebook

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Uma faixa de cores para a gaveta da cozinha: o que pH 3,5 realmente significa.

## O que faz

Explora a escala de pH por 16 substâncias domésticas (suco de limão 2,4 ao desentupidor 14,0, nomes em EN/PT/ES). Para qualquer pH informado, reporta a classificação (ácido / quase neutro / básico), a cor aproximada do indicador universal, a concentração de H+ [H+] = 10^-pH, quantas vezes é mais ácido que o neutro e a substância doméstica mais próxima na escala.

![Print da interface](assets/print.png)

![Gráfico gerado pelo próprio código](assets/grafico.svg)

## Demo

```sh
./bin/ara1603 demo
./bin/ara1603 ph exemplo/ph.json
```

A demo examina pH 3,5: ácido, cor de indicador amarelo-alaranjada, [H+] ≈ 3,16e-4 mol/L, cerca de 3162× mais ácido que o neutro — substância mais próxima: suco de laranja.

## Como rodar

```sh
make test
make demo
make serve   # http://127.0.0.1:16030
```

The web interface is fully trilingual (English by default, Português and
Español in the EN/PT/ES selector; the choice is saved in localStorage).
A interface web é trilíngue completa (inglês padrão, português e espanhol no
seletor EN/PT/ES, preferência salva). La interfaz web es trilingüe completa
(inglés por defecto, portugués y español en el selector EN/PT/ES).

## API (somente local)

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface |
| `GET /api/health` | `{"ok":true,"agente":"ara1603","porta":16030}` |
| `GET /api/demo` | Deterministic offline demo (JSON) |
| `POST /api/ph` | Main analysis (JSON in, JSON out) |

## Testes

```sh
make check
```

Tests cover the domain core, the three interface languages (same i18n keys in
EN/PT/ES, selector, linked READMEs) and the deterministic chart.

## Privacidade

Local-first: binds only to `127.0.0.1:16030`, standard library only, zero
dependencies, no external network, no CDN, no telemetry, no account.

## Limites honestos

Os valores domésticos de pH são faixas típicas de livro, não medições da sua amostra; valores reais variam com marca, diluição e temperatura. As cores do indicador são aproximação interpolada do indicador universal. As faixas de classificação (ácido < 6,5, básico > 7,5) são simplificação didática.

Caderno educacional: o pH sozinho não diz se algo é seguro para tocar, beber ou misturar (água sanitária + ácido pode liberar gás cloro). Siga os rótulos e as orientações oficiais de segurança; nunca misture produtos de limpeza.

## Licença

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
