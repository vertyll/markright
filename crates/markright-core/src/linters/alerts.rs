//! The alerts linter: an alert names an allowed type, its tag stands on a line of its own, and it is not nested in a
//! list or another blockquote, where GitHub renders it as a plain quote.

use std::sync::LazyLock;

use regex::Regex;

use super::{About, Context, DocumentLinter, Example};
use crate::issue::Finding;
use crate::markdown::{BlockKind, Document};
use crate::{Error, FIRST_RELEASE};

static ALERT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\t\n\f\r ]*>[\t\n\f\r ]*\[!([A-Za-z]+)]").expect("valid pattern"));

/// The first line of a blockquote that opens with an alert tag, behind any list markers and outer quotes.
static NESTED_ALERT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[\t ]*(?:>|[-*+]|[0-9]{1,9}[.)]))*[\t ]*>[\t ]*\[![A-Za-z]+]").expect("valid pattern")
});

pub(super) struct Alerts;

impl DocumentLinter for Alerts {
    fn about(&self) -> About {
        About {
            name: "alerts",
            description: "an alert tag is one of the allowed types, is followed by an empty `>` line, and is not nested in a list or blockquote",
            since: FIRST_RELEASE,
            example: Example::new(
                "> [!INFO]\n> Restart the service after a change.\n",
                "> [!NOTE]\n>\n> Restart the service after a change.\n",
            ),
        }
    }

    fn check(&self, context: &Context<'_>, path: &str, document: &Document) -> Result<Vec<Finding>, Error> {
        let allowed = &context.settings.alerts.types;
        let mut out = Vec::new();
        for (i, line) in document.lines.iter().enumerate() {
            let Some(kind) = ALERT
                .captures(&line.text)
                .filter(|_| !line.code)
                .map(|captures| captures[1].to_owned())
            else {
                continue;
            };
            if !allowed.contains(&kind) {
                let message = format!("unknown alert type [!{kind}] (allowed: {})", allowed.join(", "));
                out.push(Finding::new(path, i + 1, message));
            }
            if document.lines.get(i + 1).is_none_or(|next| next.text.trim() != ">") {
                out.push(Finding::new(
                    path,
                    i + 1,
                    "alert tag must be followed by an empty > line",
                ));
            }
        }
        for block in &document.blocks {
            if block.kind == BlockKind::BlockQuote
                && block.depth > 0
                && document
                    .lines
                    .get(block.first - 1)
                    .is_some_and(|line| !line.code && NESTED_ALERT.is_match(&line.text))
            {
                out.push(Finding::new(
                    path,
                    block.first,
                    "alert nested in a list or blockquote renders as a plain quote; move it to the top level",
                ));
            }
        }
        out.sort_by_key(|finding| finding.line);
        Ok(out)
    }
}
