# ARA 1603 — pH Scale Notebook

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Una franja de colores para el cajón de la cocina: qué significa realmente pH 3,5.

## Qué hace

Explora la escala de pH con 16 sustancias domésticas (jugo de limón 2,4 al desatascador 14,0, nombres en EN/PT/ES). Para cualquier pH ingresado reporta la clasificación (ácido / casi neutro / básico), el color aproximado del indicador universal, la concentración de H+ [H+] = 10^-pH, cuántas veces es más ácido que el neutro y la sustancia doméstica más cercana en la escala.

![Captura de la interfaz](assets/print.png)

![Gráfico generado por el propio código](assets/grafico.svg)

## Demo

```sh
./bin/ara1603 demo
./bin/ara1603 ph exemplo/ph.json
```

La demo examina pH 3,5: ácido, color de indicador amarillo anaranjado, [H+] ≈ 3,16e-4 mol/L, unas 3162× más ácido que el neutro; sustancia más cercana: jugo de naranja.

## Cómo ejecutarlo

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

## API (solo local)

| Route | Description |
|---|---|
| `GET /` | Trilingual web interface |
| `GET /api/health` | `{"ok":true,"agente":"ara1603","porta":16030}` |
| `GET /api/demo` | Deterministic offline demo (JSON) |
| `POST /api/ph` | Main analysis (JSON in, JSON out) |

## Pruebas

```sh
make check
```

Tests cover the domain core, the three interface languages (same i18n keys in
EN/PT/ES, selector, linked READMEs) and the deterministic chart.

## Privacidad

Local-first: binds only to `127.0.0.1:16030`, standard library only, zero
dependencies, no external network, no CDN, no telemetry, no account.

## Límites honestos

Los valores domésticos de pH son rangos típicos de libro, no mediciones de tu muestra; los valores reales varían con marca, dilución y temperatura. Los colores del indicador son una aproximación interpolada del indicador universal. Las bandas de clasificación (ácido < 6,5, básico > 7,5) son una simplificación didáctica.

Cuaderno educativo: el pH solo no dice si algo es seguro para tocar, beber o mezclar (lejía + ácido puede liberar gas cloro). Sigue las etiquetas y las guías oficiales de seguridad; nunca mezcles productos de limpieza.

## Licencia

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
