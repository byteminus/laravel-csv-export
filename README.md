# Laravel CSV Export

Encode CSV one row at a time and stream those rows from a Laravel Rust or Axum
endpoint. Fields containing commas, quotes or line breaks are quoted by the
CSV writer. Each encoded row ends in CRLF.

## Install

```toml
[dependencies]
laravel-csv-export = { git = "https://github.com/byteminus/laravel-csv-export.git", tag = "v1.0.0" }
```

## Laravel Rust

Add compatible `axum` 0.8 and `futures-util` 0.3 dependencies for this example.
The iterator and its items have to be owned when constructing a response body.
This example uses an array and includes a header row.

```rust
use axum::body::Body;
use futures_util::stream;
use laravel::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use laravel::prelude::*;
use laravel_csv_export::{stream_rows, CellPolicy};

pub async fn inventory_csv() -> Response {
    let rows = [
        ["product", "quantity"],
        ["tea", "2"],
        ["rice, long grain", "4"],
    ];
    let records = stream_rows(rows, CellPolicy::Preserve);
    (
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8"),
            (CONTENT_DISPOSITION, "attachment; filename=inventory.csv"),
        ],
        Body::from_stream(stream::iter(records)),
    ).into_response()
}
```

Register `route.get("/inventory.csv", inventory_csv);` on your router.
`encode_row` is also usable inside an async stream when the row source is a
database cursor.

`CellPolicy::Preserve` keeps exact field text for trusted data or automated
ingestion. Choose `CellPolicy::PrefixSpreadsheetFormulas` to prefix cells with
formula-like leading characters for spreadsheet-oriented downloads containing
untrusted text. This changes the CSV value and is not portable protection
across all spreadsheet applications. For controlled spreadsheet workflows,
prefer a format that can explicitly mark cells as text.

```sh
cargo run --example export_csv
cargo test --all-targets
```

[MIT license](LICENSE). Independent community package.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.
