//! The table-delimiter linter: rows written as a table have the delimiter row that makes them one.

use super::{About, Context, DocumentLinter, Example};
use crate::Error;
use crate::issue::Finding;
use crate::markdown::{BlockKind, Document, table_cells};

pub(super) struct TableDelimiter;

impl DocumentLinter for TableDelimiter {
    fn about(&self) -> About {
        About {
            name: "table-delimiter",
            description: "a table has a delimiter row under its header, with as many cells; without it, it is text",
            since: "v0.5.0",
            example: Example::new(
                "| Name | Role |\n| markright | linter |\n",
                "| Name | Role |\n|---|---|\n| markright | linter |\n",
            ),
        }
    }

    /// Two or more rows in a row that the parser left in a paragraph, reported once, on the first of them.
    fn check(&self, _: &Context<'_>, path: &str, document: &Document) -> Result<Vec<Finding>, Error> {
        let mut found = Vec::new();
        for paragraph in document
            .blocks
            .iter()
            .filter(|block| block.kind == BlockKind::Paragraph)
        {
            let mut first = paragraph.first;
            for rows in document.lines[paragraph.first - 1..paragraph.last]
                .chunk_by(|above, below| is_closed_row(&above.text) == is_closed_row(&below.text))
            {
                if let [header, second, ..] = rows
                    && is_closed_row(&header.text)
                    && let Some(message) = fault(&header.text, &second.text)
                {
                    found.push(Finding::new(path, first, message));
                }
                first += rows.len();
            }
        }
        Ok(found)
    }
}

/// Why `header` with `second` under it starts no table; none when the rows themselves are not the reason.
fn fault(header: &str, second: &str) -> Option<String> {
    let delimiter = table_cells(second);
    if !delimiter.iter().all(|cell| is_delimiter(cell)) {
        return Some("table without a delimiter row under its header, so it renders as text".to_owned());
    }
    let (n, header) = (delimiter.len(), table_cells(header).len());
    (n != header).then(|| {
        format!("the delimiter row and the header differ in cells, {n} and {header}, so the table renders as text")
    })
}

/// Whether `line` has a `|` at both ends, as nothing but a table row is likely to: a single one starts or ends many
/// other lines.
fn is_closed_row(line: &str) -> bool {
    let line = line.trim();
    line.len() > 1 && line.starts_with('|') && line.ends_with('|') && !line.ends_with("\\|")
}

/// Whether `cell` is one of a delimiter row: dashes, with a colon at either end or at both.
fn is_delimiter(cell: &str) -> bool {
    let dashes = cell.strip_prefix(':').unwrap_or(cell);
    let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
    !dashes.is_empty() && dashes.bytes().all(|byte| byte == b'-')
}
