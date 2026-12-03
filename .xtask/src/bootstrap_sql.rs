//! Regenerate `backends/migrations/postgres/0002_bootstrap/up.sql` from
//! `schemas/bootstrap.sql`.
//!
//! `schemas/bootstrap.sql` holds the hand-written SQL: identifier and
//! timestamp defaults, the `updated_at` trigger, the state machines, indexes
//! and foreign keys. Until the docs revamp of 2026-12-03 it lived as the
//! eleven fenced `sql` blocks of §2.10 of `docs/architecture.md`, and this
//! module sliced them out of the page. The file is those blocks, cut by
//! the same rules (each block right-trimmed, one `\n` appended, blocks
//! joined with a blank line), so the output is byte-identical.
//!
//! Port of the deleted `ci/gen-bootstrap-sql.py`. Its output IS a committed
//! migration, applied to real databases, so a subtle change here would not
//! fail loudly: it would generate a migration that differs from what a
//! reviewer expects. `cargo xtask bootstrap-sql-check` diffs the generated
//! file against the committed one on every run of the `migrations` job.
//!
//! # What it does
//!
//! 1. Read `schemas/bootstrap.sql`.
//! 2. Replace two literal, multi-line "`-- ... repeat for every table using
//!    @use(Timestamps)`" placeholders with one generated block per
//!    timestamped table. The search text keeps the source's own (17- and
//!    4-space) indentation; the generated replacement uses its own (12-
//!    and 4-space) indentation. Those numbers are copied from what the
//!    source and the committed migration each already used.
//! 3. Prepend a fixed header.
//!
//! # The header names the old source on purpose
//!
//! [`HEADER`] still says the migration is generated from
//! `docs/architecture.md` section 2.10. Changing it would change the bytes
//! of `0002_bootstrap/up.sql`, a migration already applied to databases.
//! The header stays as it is; `docs/architecture.md` points here.
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const SOURCE: &str = "schemas/bootstrap.sql";
const OUTPUT: &str = "backends/migrations/postgres/0002_bootstrap/up.sql";

/// `ts` in the Python script, verbatim and in the same order — the models
/// that `@use(Timestamps)` and therefore need a `created_at`/`updated_at`
/// default plus a `touch_updated_at` trigger. Models with their own one-off
/// timestamp default (`DeliveryReceipt`, `AuditAnchor`, `RouteValidation`)
/// are deliberately absent — they are hand-written directly in
/// `schemas/bootstrap.sql`, not generated from this list.
const TIMESTAMPED_MODELS: [&str; 19] = [
    "App",
    "AppClient",
    "OauthClient",
    "OauthSigningKey",
    "ClientAssertion",
    "SenderId",
    "SenderIdRegistration",
    "Provider",
    "Route",
    "OperatorPrefixRule",
    "Message",
    "MessagePart",
    "Job",
    "OptOut",
    "ConsentRecord",
    "WebhookEndpoint",
    "User",
    "Role",
    "UserCredential",
];

/// Byte-for-byte the Python `hdr` triple-quoted string (see the module doc
/// for why it still names `docs/architecture.md`).
const HEADER: &str = "-- 0002_bootstrap / up.sql\n\
--\n\
-- Everything cratestack-migrate does not emit: identifier and timestamp\n\
-- defaults, the updated_at trigger, the two state machines, non-unique and\n\
-- partial indexes, and foreign keys.\n\
--\n\
-- Generated from docs/architecture.md section 2.10 by cargo xtask bootstrap-sql.\n\
-- Do not hand-edit: edit the document, regenerate, and commit both.\n\
\n";

pub struct Stats {
    pub line_count: usize,
    pub table_count: usize,
}

/// `tbl()` in the Python: insert `_` before every uppercase letter that
/// isn't the first character, lowercase the result, then pluralise with
/// the same naive `ends_with('s') ? +"es" : +"s"` rule the emitter itself
/// uses elsewhere (`AGENTS.md`'s own "`pluralize()` is naive" note).
fn table_name(model: &str) -> String {
    let mut snake = String::with_capacity(model.len() + 4);
    for (i, c) in model.chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            snake.push('_');
        }
        snake.push(c.to_ascii_lowercase());
    }
    if snake.ends_with('s') {
        snake.push_str("es");
    } else {
        snake.push('s');
    }
    snake
}

/// Steps 1-3 of this module's own doc, producing the full file contents
/// plus the raw (pre-header) line count used for the printed stat.
fn render(joined: &str) -> Result<(String, usize), String> {
    let tables: Vec<String> = TIMESTAMPED_MODELS.iter().map(|m| table_name(m)).collect();

    let timestamps_search = format!(
        "ALTER TABLE apps ALTER COLUMN created_at SET DEFAULT now(),\n\
         {}ALTER COLUMN updated_at SET DEFAULT now();\n\
         -- ... repeat for every table using @use(Timestamps)",
        " ".repeat(17)
    );
    let timestamps_replacement = tables
        .iter()
        .map(|t| {
            format!(
                "ALTER TABLE {t} ALTER COLUMN created_at SET DEFAULT now(),\n\
                 {}ALTER COLUMN updated_at SET DEFAULT now();",
                " ".repeat(12)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let trigger_search = format!(
        "CREATE TRIGGER apps_touch BEFORE UPDATE ON apps\n\
         {}FOR EACH ROW EXECUTE FUNCTION touch_updated_at();\n\
         -- ... repeat for every table using @use(Timestamps)",
        " ".repeat(4)
    );
    let trigger_replacement = tables
        .iter()
        .map(|t| {
            format!(
                "CREATE TRIGGER {t}_touch BEFORE UPDATE ON {t}\n\
                 {}FOR EACH ROW EXECUTE FUNCTION touch_updated_at();",
                " ".repeat(4)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let raw = joined
        .replace(&timestamps_search, &timestamps_replacement)
        .replace(&trigger_search, &trigger_replacement);

    if raw.contains("repeat for every table") {
        return Err(
            "bootstrap-sql: a 'repeat for every table' placeholder survived both \
             replacements — the search text no longer matches schemas/bootstrap.sql \
             verbatim (indentation or wording drifted)"
                .to_owned(),
        );
    }

    // The stat this module prints counts `raw` only, not the header — same
    // as the Python original, whose own `print(f"{len(raw.splitlines())}
    // ...")` runs before `hdr` is ever prepended.
    let raw_line_count = raw.lines().count();

    let mut out = String::with_capacity(HEADER.len() + raw.len());
    out.push_str(HEADER);
    out.push_str(&raw);
    Ok((out, raw_line_count))
}

pub fn generate(root: &Path, output: &Path) -> Result<Stats, String> {
    let source = fs::read_to_string(root.join(SOURCE)).map_err(|e| format!("{SOURCE}: {e}"))?;
    let (rendered, raw_line_count) = render(&source)?;
    fs::write(output, &rendered).map_err(|e| format!("{}: {e}", output.display()))?;
    Ok(Stats {
        line_count: raw_line_count,
        table_count: TIMESTAMPED_MODELS.len(),
    })
}

/// `just bootstrap-sql-check` / the `migrations` CI job: regenerate into a
/// scratch file and diff against the committed migration.
pub fn check(root: &Path) -> Result<(), String> {
    let source = fs::read_to_string(root.join(SOURCE)).map_err(|e| format!("{SOURCE}: {e}"))?;
    let (rendered, _) = render(&source)?;
    let committed_path = root.join(OUTPUT);
    let committed = fs::read_to_string(&committed_path)
        .map_err(|e| format!("{}: {e}", committed_path.display()))?;

    if rendered == committed {
        println!("bootstrap-sql-check: OK — {OUTPUT} matches {SOURCE}");
        return Ok(());
    }

    let mut msg = String::new();
    let _ = writeln!(
        msg,
        "{OUTPUT} is stale — regenerate it with `cargo xtask bootstrap-sql {OUTPUT}`\n"
    );
    for diff_line in crate::diff::line_diff(&committed, &rendered) {
        msg.push_str(&diff_line);
        msg.push('\n');
    }
    Err(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_name_matches_the_naive_pluraliser() {
        assert_eq!(table_name("App"), "apps");
        assert_eq!(table_name("AppClient"), "app_clients");
        assert_eq!(table_name("OauthSigningKey"), "oauth_signing_keys");
        assert_eq!(
            table_name("SenderIdRegistration"),
            "sender_id_registrations"
        );
        assert_eq!(table_name("OptOut"), "opt_outs");
        assert_eq!(table_name("UserCredential"), "user_credentials");
    }

    #[test]
    fn render_fails_loudly_if_a_placeholder_survives() {
        let source = "-- ... repeat for every table using @use(Timestamps)\n";
        assert!(render(source).is_err());
    }

    #[test]
    fn render_prepends_the_header() {
        let (out, lines) = render("SELECT 1;\n").unwrap();
        assert_eq!(out, format!("{HEADER}SELECT 1;\n"));
        assert_eq!(lines, 1);
    }
}
