use std::io::{self, Write};

use laravel_csv_export::{stream_rows, CellPolicy};

fn main() -> io::Result<()> {
    let rows = [
        ["product", "quantity"],
        ["tea", "2"],
        ["rice, long grain", "4"],
    ];
    let mut output = io::stdout().lock();
    for record in stream_rows(rows, CellPolicy::Preserve) {
        output.write_all(&record?)?;
    }
    Ok(())
}
