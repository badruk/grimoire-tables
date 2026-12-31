# Tables

**The CODATA physical constants beside your notes: by topic, by name or by symbol.**

[![Grimoire 2.3.0+](https://img.shields.io/badge/Grimoire-2.3.0%2B-black)](https://github.com/grimoire-notes) ![Rust + WebAssembly](https://img.shields.io/badge/Rust-WebAssembly-black) ![MIT](https://img.shields.io/badge/licence-MIT-black)

[English](#install) · [Italiano](#italiano)

<p align="center">
  <img src="docs/screenshots/list.png" width="32%" alt="The list of constants">
  <img src="docs/screenshots/search.png" width="32%" alt="Searching for planck">
  <img src="docs/screenshots/detail.png" width="32%" alt="The Planck constant: value, uncertainty, unit">
</p>

<p align="center"><em>Browse, search, then open a constant for its full value, uncertainty and unit.</em></p>

A widget for [Grimoire](https://github.com/grimoire-notes), the handwriting notebook for Kindle Scribe. It floats over the page you are writing on and works offline.

## Install

- In Grimoire's **Package Store**, use the repository button and enter `badruk/grimoire-tables`; or
- in a notebook, open **Widgets → Manage widgets → Install from repository** and enter `badruk/grimoire-tables`.

Requires Grimoire 2.3.0 or later.

## Settings

- **Language**: English or Italiano.
- **Powers of ten**: `× 10ⁿ` or `e` notation.
- **Significant figures**: All, 3, 4, 5 or 6 (default 4). A rounded value is shown with a leading `≈`.

## Data source

CODATA 2022 recommended values, from NIST: <https://physics.nist.gov/cuu/Constants/>. Only these constants are included.

## Disclaimer

Values for reference only, with no warranty of correctness; the author accepts no liability for their use. Source: CODATA 2022 (NIST).

## Build from source

You need Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`).

```
make test      # unit tests
make package   # builds tables.bin and updates package.yaml's sha256 and size
make headless  # optional: runs the widget in Grimoire's headless runner (needs a
               # grimoire-scribe checkout built with `make headless`, at GRIMOIRE_SRC,
               # default ../grimoire-scribe); screenshots go to $CARGO_TARGET_DIR/shots
```

## License

MIT, see `LICENSE`.

## More Grimoire widgets

- [Daily Calculus](https://github.com/badruk/grimoire-daily-calculus): a derivative, an integral and a limit a day
- [Daily Latin](https://github.com/badruk/grimoire-daily-latin): a Latin passage a day to translate
- [Daily Physics](https://github.com/badruk/grimoire-daily-physics): a high-school physics problem a day

---

# Italiano

**Le costanti fisiche CODATA accanto ai tuoi appunti: per argomento, nome o simbolo.** Un widget per [Grimoire](https://github.com/grimoire-notes), il quaderno per Kindle Scribe: sta sopra la pagina su cui scrivi e funziona senza rete.

## Installazione

- Nel **Package Store** di Grimoire usa il pulsante del repository e inserisci `badruk/grimoire-tables`; oppure
- in un quaderno apri **Widget → Manage widgets → Install from repository** e inserisci `badruk/grimoire-tables`.

Richiede Grimoire 2.3.0 o successivo.

## Impostazioni

- **Language**: English o Italiano.
- **Powers of ten**: notazione `× 10ⁿ` oppure `e`.
- **Significant figures**: All, 3, 4, 5 o 6 (predefinito 4). Un valore arrotondato è mostrato con un `≈` iniziale.

## Fonte dei dati

Valori raccomandati CODATA 2022, dal NIST: <https://physics.nist.gov/cuu/Constants/>. Sono incluse solo queste costanti.

## Avvertenza

Valori a scopo indicativo, senza garanzia di correttezza; l'autore non è responsabile dell'uso che se ne fa. Fonte: CODATA 2022 (NIST).

## Compilare dai sorgenti

Serve Rust con il target `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`).

```
make test      # test unitari
make package   # compila tables.bin e aggiorna sha256 e size di package.yaml
make headless  # facoltativo: esegue il widget nel runner headless di Grimoire
               # (serve un checkout di grimoire-scribe compilato con `make headless`,
               # in GRIMOIRE_SRC, predefinito ../grimoire-scribe)
```

## Licenza

MIT, vedi `LICENSE`.

## Altri widget per Grimoire

- [Daily Calculus](https://github.com/badruk/grimoire-daily-calculus): una derivata, un integrale e un limite al giorno
- [Daily Latin](https://github.com/badruk/grimoire-daily-latin): un brano latino al giorno da tradurre
- [Daily Physics](https://github.com/badruk/grimoire-daily-physics): un problema di fisica liceale al giorno
