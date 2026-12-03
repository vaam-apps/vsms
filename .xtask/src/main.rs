//! Repository automation for vsms. Run via `cargo xtask <cmd>` or `just`.
//!
//! This crate exists because the maintainer's standing direction is: no bash
//! (or Python) script survives in this repo — `xtask` plus Docker, for full
//! portability. Every subcommand here is a straight port of a script that
//! used to live under `ci/` (or `sdks/rust/vsms-sdk-rust/`); the deleted
//! original is named in each module's own doc comment, along with anything
//! non-obvious found while porting it.
//!
//! Structure: one module per check, so a future subcommand only ever
//! conflicts with the `match` arm in [`main`], never with another check's
//! internals. Deliberately depends on nothing that expands
//! `include_server_schema!` (no `sms-api`, no `cratestack`) — that macro is
//! memory-hungry (see the root `AGENTS.md`'s "Build cost" section), and
//! `cargo xtask` should stay fast regardless of what else is building.

// This is a CLI; stdout/stderr are its output medium, not stray debugging.
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod bootstrap_sql;
mod chart_render;
mod config_literal_secrets;
mod cratestack_pin;
mod diff;
mod docs_drift;
mod docs_pdf;
mod migrations_current;
mod node_sdk_types;
mod parity;
mod pin_copies;
mod r6_ui_layers;
mod raw_sqlx;
mod release_versions;
mod sdk_parity;
mod sdk_schema;
mod secret_env_args;
mod workflow_paths;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "help".to_owned());
    let root = repo_root();

    let result = match cmd.as_str() {
        "no-raw-sqlx" => raw_sqlx::run(&root),
        "parity" => parity::run(&root),
        "docs-pdf" => docs_pdf::run(&root),
        "docs-drift" => docs_drift::run(&root),
        "workflow-paths" => workflow_paths::run(&root),
        "r6" => r6_ui_layers::run(&root),
        "secret-env-args" => secret_env_args::run(&root),
        "config-literal-secrets" => config_literal_secrets::run(&root),
        "chart-render" => chart_render::run(&root),
        "bootstrap-sql" => {
            let Some(out) = args.next() else {
                eprintln!("usage: cargo xtask bootstrap-sql <output-path>");
                return ExitCode::FAILURE;
            };
            bootstrap_sql::generate(&root, Path::new(&out)).map(|stats| {
                println!(
                    "{} lines, {} timestamped tables",
                    stats.line_count, stats.table_count
                );
            })
        }
        "bootstrap-sql-check" => bootstrap_sql::check(&root),
        "sdk-parity-check" => sdk_parity::run(&root),
        "sdk-schema-check" => sdk_schema::check(&root),
        "sdk-schema-vendor" => sdk_schema::vendor(&root),
        "cratestack-pin" => cratestack_pin::read_pin(&root).map(|v| println!("{v}")),
        "cratestack-pin-check" => pin_copies::run(&root),
        "migrations-current" => migrations_current::run(&root),
        "node-sdk-types-check" => node_sdk_types::run(&root),
        "release-versions" => release_versions::run(&root),
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown command: {other}\n\n{}", help_text())),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("xtask: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!("{}", help_text());
}

fn help_text() -> &'static str {
    "usage: cargo xtask <command>\n\n\
     commands:\n  \
     no-raw-sqlx          R1 — no raw sqlx outside the named exceptions\n  \
     parity                R2 — state diagrams and transition tables agree\n  \
     r6                    R6 — no CSS classes or raw markup in view files\n  \
     secret-env-args       no clap arg bound to a secret env var prints its value in --help\n  \
     config-literal-secrets no committed livemode config/application*.yml carries a literal secret\n  \
     chart-render          helm lint --strict and helm template the chart; the overlay ConfigMap is the one mounted; every guard fires (needs helm)\n  \
     bootstrap-sql <out>   regenerate 0002_bootstrap/up.sql from schemas/bootstrap.sql\n  \
     bootstrap-sql-check   fail if 0002_bootstrap/up.sql has drifted from schemas/bootstrap.sql\n  \
     sdk-schema-check      fail if the vendored SDK schema has drifted\n  \
     sdk-parity-check      fail if the Rust and Node SDKs would bind different bytes (audience, one operation table, the webhook delivery contract)\n  \
     sdk-schema-vendor     refresh the vendored SDK schema copy\n  \
     cratestack-pin         print the pinned cratestack version from Cargo.toml\n  \
     cratestack-pin-check   every other copy of that pin (codec-json, the two client manifests, ci/runner/Dockerfile) matches it\n  \
     migrations-current    fail if 0001_init has drifted from `cratestack migrate diff`\n  \
     workflow-paths        fail if a workflow names a path that does not exist\n  \
     docs-drift            fail if a doc, config or string names a missing path\n  \
     node-sdk-types-check  fail if the Node SDK's hand-written enum unions drift from schema.cstack\n  \
     release-versions      every version release-please owns agrees, and every line it rewrites is still annotated\n  \
     docs-pdf              merge the docs into one PDF book (pandoc + Typst, needs docker)"
}

/// The directory containing this crate's own `Cargo.toml`'s parent — i.e.
/// the workspace root, since `.xtask` lives directly under it.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf()
}
