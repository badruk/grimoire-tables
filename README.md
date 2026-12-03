# Tables

A widget for [Grimoire](https://github.com/grimoire-notes) (Kindle Scribe notebooks) that shows the CODATA physical constants: browse them by topic, search by name or symbol, and open a constant to see its value, uncertainty and unit. Written in Rust, compiled to WebAssembly. Requires Grimoire 2.3.0 or later.

## Install

- In Grimoire's Package Store, use the repository button and enter `badruk/grimoire-tables`; or
- in a notebook, open Widgets, then Manage widgets, then Install from repository, and enter `badruk/grimoire-tables`.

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

---

# Tables (italiano)

Un widget per [Grimoire](https://github.com/grimoire-notes) (quaderni di Kindle Scribe) che mostra le costanti fisiche CODATA: si sfogliano per argomento, si cercano per nome o simbolo e si apre una costante per vedere valore, incertezza e unità. Scritto in Rust, compilato in WebAssembly. Richiede Grimoire 2.3.0 o successivo.

## Installazione

- Nel Package Store di Grimoire usa il pulsante del repository e inserisci `badruk/grimoire-tables`; oppure
- in un quaderno apri Widget, poi Manage widgets, poi Install from repository, e inserisci `badruk/grimoire-tables`.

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
