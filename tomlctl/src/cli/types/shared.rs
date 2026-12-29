//! Argument bundles flattened into many verbs: the integrity, stamping and
//! query option groups, the lists of ids, and the help of a payload flag.

use clap::{Arg, Args};

use super::LegacyShortcuts;

/// The help of a flag read by `io::read_ndjson_source`: what its rows are,
/// then the sources it takes.
macro_rules! ndjson_source {
    ($rows:literal) => {
        concat!(
            $rows,
            ": `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
        )
    };
}
pub(crate) use ndjson_source;

/// The help of an argument read by `io::read_json_value_from_arg`: what the
/// value is, then the sources it takes.
macro_rules! json_payload {
    ($value:literal) => {
        concat!(
            $value,
            "; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
        )
    };
}
pub(crate) use json_payload;

/// Sets the help of a flattened [`ItemIds`] / [`TaskIds`] positional, for a
/// verb's `#[command(mut_args(..))]`. `mut_args` edits in place, where
/// `mut_arg` would move the positional last in `capabilities` order.
pub(crate) fn ids_help(help: &'static str) -> impl FnMut(Arg) -> Arg {
    move |a| if a.get_id() == "ids" { a.help(help) } else { a }
}

/// Lifts the flattened ids positional's requirement when `flag` is present,
/// for a verb whose flag stands in for the ids. A `conflicts_with` alone does
/// not: clap still demands the positional. That flag's own conflict names both
/// `ids` and `id`.
pub(crate) fn ids_optional_under(flag: &'static str) -> impl FnMut(Arg) -> Arg {
    move |a| {
        if a.get_id() == "ids" {
            a.required_unless_present(flag)
        } else {
            a
        }
    }
}

/// Declares a list of ids taken positionally or through the hidden `--id`
/// spelling. Read one only through `into_ids`: the positional alone is empty
/// on an `--id`-only call. Each verb sets the positional's help via
/// [`ids_help`].
macro_rules! id_list {
    ($(#[$doc:meta])* $name:ident, $id:ident) => {
        $(#[$doc])*
        #[derive(Args, Clone)]
        pub(crate) struct $name {
            #[arg(
                required_unless_present = "id",
                num_args = 1..,
                value_delimiter = ',',
                value_name = "ID,..."
            )]
            ids: Vec<$id>,
            /// Recovers the guessed flag spelling; appended to the positional ids.
            #[arg(
                long = "id",
                alias = "ids",
                hide = true,
                value_delimiter = ',',
                value_name = "ID,..."
            )]
            id: Vec<$id>,
        }

        impl $name {
            pub(crate) fn into_ids(self) -> Vec<$id> {
                let mut ids = self.ids;
                ids.extend(self.id);
                ids
            }
        }
    };
}

id_list! {
    /// Text ids, checked by the verb.
    ItemIds, String
}
id_list! {
    /// Numeric task ids; clap refuses any other text.
    TaskIds, u32
}

#[cfg(test)]
impl ItemIds {
    pub(crate) fn of(ids: &[&str]) -> Self {
        Self {
            ids: ids.iter().map(|id| (*id).to_string()).collect(),
            id: Vec::new(),
        }
    }
}

/// Read-only integrity options. Read paths honour only
/// `--verify-integrity` — the other three flags (`--allow-outside`,
/// `--no-write-integrity`, `--strict-integrity`) are write-side concepts
/// that would be silently no-ops on a read, so they're structurally kept
/// off read subcommands.
///
/// `--strict-read` turns the "missing file → silent default" branches
/// (the `backlog` read verbs, `inputs list`, `owners list`, `agents list`,
/// `review stats`)
/// into a tagged `kind=not_found` error. On every other read subcommand the
/// flag is a benign no-op — `io::read_toml`, or `review::store::load` for the
/// `review` verbs, already surfaces `kind=not_found` on a missing file, so
/// passing `--strict-read` there changes nothing. The flag lives here (rather
/// than only on the defaulting verbs) so `ReadIntegrityArgs` retains its
/// "every read subcommand carries the same read-side switches" contract;
/// adding the bit to a single variant would fork that surface.
#[derive(Args, Clone)]
#[command(next_help_heading = "Integrity options")]
pub(crate) struct ReadIntegrityArgs {
    /// Before any read operation, verify the target file against its
    /// `<file>.sha256` sidecar. Errors if the sidecar is missing or the
    /// digest disagrees. Never auto-repairs.
    #[arg(long = "verify-integrity")]
    pub(crate) verify_integrity: bool,

    /// Error on a missing target file (`kind=not_found`) instead of returning
    /// an empty default. Only the defaulting reads change: the `backlog` read
    /// verbs, `inputs list` and `owners list` (an empty store), `agents list`
    /// (`[]`) and `review stats` (no stores); `items list` / `items get` already error
    /// on a missing file. Pass `--strict-read` when the caller needs to
    /// distinguish "no matches in an existing store" from "store does not
    /// exist".
    ///
    /// Fires BEFORE `--verify-integrity` — a missing file yields
    /// `kind=not_found`, not `kind=integrity`, even when both flags are set.
    #[arg(
        long = "strict-read",
        help = "Error on missing file instead of returning empty default (kind=not_found)"
    )]
    pub(crate) strict_read: bool,
}

impl ReadIntegrityArgs {
    /// Neither check, for a read no command line passed the flags to.
    pub(crate) fn unverified() -> Self {
        Self {
            verify_integrity: false,
            strict_read: false,
        }
    }
}

/// Write-side integrity/containment flags. `--verify-integrity` checks an
/// existing target under the writer's lock before it is read, because the
/// write would otherwise re-digest the bytes and launder a mismatch; the other
/// flags only have a semantic hook on write paths.
#[derive(Args, Clone)]
#[command(next_help_heading = "Integrity options")]
pub(crate) struct WriteIntegrityArgs {
    /// Allow write operations on files outside the current repo's `.claude/` directory.
    /// By default, writes are refused if the canonical target path is not under
    /// `<git-top-level>/.claude/` (or the CWD, if not in a git repo). Use this to
    /// intentionally edit a flow file in another location.
    #[arg(long = "allow-outside")]
    pub(crate) allow_outside: bool,

    /// Suppress writing the `<file>.sha256` integrity sidecar. Default behaviour
    /// is to write a sidecar alongside every TOML write (standard `sha256sum`
    /// format: `<hex>  <basename>\n`). Pass this flag to opt out, e.g. when the
    /// target filesystem does not tolerate an extra sidecar file.
    #[arg(long = "no-write-integrity")]
    pub(crate) no_write_integrity: bool,

    /// Before reading an existing target, verify it against its
    /// `<file>.sha256` sidecar. Errors if the sidecar is missing or the
    /// digest disagrees, and writes nothing. Never auto-repairs.
    #[arg(long = "verify-integrity")]
    pub(crate) verify_integrity: bool,

    /// Treat an integrity-sidecar write failure as a hard error instead of a
    /// stderr warning. Off by default — the primary data is already durable
    /// on disk by the time the sidecar is attempted, so a failed sidecar is
    /// usually recoverable by re-running the write. Pass this flag on a
    /// tight-integrity path (e.g. signed-artifact builds) where a missing or
    /// stale sidecar must fail CI.
    #[arg(long = "strict-integrity")]
    pub(crate) strict_integrity: bool,

    /// Refuse to auto-create a missing target file; restore the strict
    /// `kind=not_found` error. Default: a missing file is created (seeded
    /// with a schema-aware skeleton for recognised flow files — `backlog.toml`,
    /// `tasks.toml`, `plan.toml` and `agents.toml` — and an empty table
    /// otherwise).
    #[arg(long = "no-create")]
    pub(crate) no_create: bool,
}

/// The strict read a write verb makes of its store before it takes the lock.
pub(crate) fn strict_read(integrity: &WriteIntegrityArgs) -> ReadIntegrityArgs {
    ReadIntegrityArgs {
        verify_integrity: integrity.verify_integrity,
        strict_read: true,
    }
}

/// `last_updated` stamping for the generic write commands (`set` and
/// `set-json`). The `tasks`, `backlog`, `inputs`, `agents`, `plan` and
/// `review` writers stamp their own stores and do not take it.
#[derive(Args, Clone)]
#[command(next_help_heading = "Integrity options")]
pub(crate) struct StampArgs {
    /// Leave the root `last_updated` as it is. By default a write that
    /// changes the document refreshes an existing root `last_updated` to
    /// today (UTC); a file without the key never gains one, and a write that
    /// sets `last_updated` itself keeps the value it sets.
    #[arg(long = "no-stamp")]
    pub(crate) no_stamp: bool,
}

/// The bypass for the generic writers' refusal of a verb-owned store
/// (`store_guard::refuse_owned_store`).
#[derive(Args, Clone)]
#[command(next_help_heading = "Integrity options")]
pub(crate) struct RawStoreArg {
    #[arg(
        long = "raw-store",
        help = "Write a verb-owned store (backlog, tasks, plan, inputs, owners, review) with this generic writer, bypassing its validator"
    )]
    pub(crate) raw_store: bool,
}

/// Clap ids of the flags that each pick a list verb's output shape, for the
/// `shape` `ArgGroup` of every verb that flattens [`QueryArgs`]. `count` is
/// declared on the verb, the others here.
pub(crate) const SHAPE_FLAGS: [&str; 5] =
    ["count", "count_by", "group_by", "pluck", "count_distinct"];

/// Flattened bundle of all `items list` query options — predicates,
/// projection, shaping, aggregation. Lives here rather than as inline
/// fields on the `List` variant so that `next_help_heading = "Query options"`
/// groups every flag under one heading in `--help` output (clap only
/// honours the attribute on a dedicated `Args` struct). Legacy shortcut
/// flags (`--status` / `--category` / `--file`) stay on
/// the variant so they retain their pre-query-engine help text; they
/// translate into `Predicate` entries in `build_query`.
#[derive(Args, Clone)]
#[command(next_help_heading = "Query options")]
pub(crate) struct QueryArgs {
    #[arg(
        long = "where",
        value_name = "KEY=VAL",
        help = "Filter: field equals value (repeatable)"
    )]
    pub(crate) where_eq: Vec<String>,
    #[arg(
        long = "where-not",
        value_name = "KEY=VAL",
        help = "Filter: field does not equal value (repeatable)"
    )]
    pub(crate) where_not: Vec<String>,
    #[arg(
        long = "where-in",
        value_name = "KEY=V1,V2,...",
        help = "Filter: field in comma-separated set (repeatable)"
    )]
    pub(crate) where_in: Vec<String>,
    #[arg(
        long = "where-has",
        value_name = "KEY",
        help = "Filter: field is present and non-empty (repeatable)"
    )]
    pub(crate) where_has: Vec<String>,
    #[arg(
        long = "where-missing",
        value_name = "KEY",
        help = "Filter: field is absent or empty (repeatable)"
    )]
    pub(crate) where_missing: Vec<String>,
    #[arg(
        long = "where-gt",
        value_name = "KEY=VAL",
        help = "Filter: field > value (repeatable)"
    )]
    pub(crate) where_gt: Vec<String>,
    #[arg(
        long = "where-gte",
        value_name = "KEY=VAL",
        help = "Filter: field >= value (repeatable)"
    )]
    pub(crate) where_gte: Vec<String>,
    #[arg(
        long = "where-lt",
        value_name = "KEY=VAL",
        help = "Filter: field < value (repeatable)"
    )]
    pub(crate) where_lt: Vec<String>,
    #[arg(
        long = "where-lte",
        value_name = "KEY=VAL",
        help = "Filter: field <= value (repeatable)"
    )]
    pub(crate) where_lte: Vec<String>,
    #[arg(
        long = "where-contains",
        value_name = "KEY=SUB",
        help = "Filter: field string contains SUB (repeatable)"
    )]
    pub(crate) where_contains: Vec<String>,
    #[arg(
        long = "where-prefix",
        value_name = "KEY=S",
        help = "Filter: field string starts with S (repeatable)"
    )]
    pub(crate) where_prefix: Vec<String>,
    #[arg(
        long = "where-suffix",
        value_name = "KEY=S",
        help = "Filter: field string ends with S (repeatable)"
    )]
    pub(crate) where_suffix: Vec<String>,
    #[arg(
        long = "where-regex",
        value_name = "KEY=PAT",
        help = "Filter: field string matches regex PAT (repeatable)"
    )]
    pub(crate) where_regex: Vec<String>,
    #[arg(
        long = "grep",
        value_name = "REGEX",
        help = "Filter: case-insensitive regex matching any of the verb's default text fields"
    )]
    pub(crate) grep: Option<String>,
    #[arg(
        long = "grep-field",
        value_name = "FIELD",
        requires = "grep",
        help = "Fields --grep searches instead of the defaults (repeatable)"
    )]
    pub(crate) grep_field: Vec<String>,
    #[arg(
        long = "exclude",
        value_name = "F1,F2,...",
        help = "Projection: drop the listed fields"
    )]
    pub(crate) exclude: Option<String>,
    #[arg(
        long = "pluck",
        value_name = "FIELD",
        help = "Projection: return a flat [value, ...] array of FIELD"
    )]
    pub(crate) pluck: Option<String>,
    #[arg(
        long = "sort-by",
        value_name = "FIELD[:asc|desc]",
        help = "Sort by FIELD (repeatable for tiebreakers)"
    )]
    pub(crate) sort_by: Vec<String>,
    #[arg(long = "offset", value_name = "N", help = "Skip the first N items")]
    pub(crate) offset: Option<usize>,
    #[arg(long = "distinct", help = "Dedup on the projected shape")]
    pub(crate) distinct: bool,
    #[arg(
        long = "group-by",
        value_name = "FIELD",
        help = "Aggregate: emit {value: [item, ...], ...}"
    )]
    pub(crate) group_by: Option<String>,
    #[arg(
        long = "count-by",
        value_name = "FIELD",
        help = "Aggregate: emit {value: N, ...}"
    )]
    pub(crate) count_by: Option<String>,
    /// Scalar-cardinality aggregate. Emits
    /// `{"count_distinct": N, "field": "<name>"}` where N is the number of
    /// distinct non-null/non-missing values of FIELD in the filtered set.
    /// Mutually exclusive with the other shape flags via the `shape`
    /// ArgGroup below (`--count`, `--count-by`, `--group-by`, `--pluck`),
    /// and mutex with `--select`/`--exclude` at the `validate_query` layer
    /// (projection on an aggregation-only shape would be ambiguous).
    #[arg(
        long = "count-distinct",
        value_name = "FIELD",
        help = "Aggregate: count distinct values of FIELD (excludes null/missing), emit {\"count_distinct\":N,\"field\":\"<name>\"}"
    )]
    pub(crate) count_distinct: Option<String>,
    #[arg(
        long = "ndjson",
        help = "Output one JSON value per line (for piping into add-many/apply)"
    )]
    pub(crate) ndjson: bool,
    /// Bare-scalar output for single-value shapes. Composes as follows:
    ///
    /// - `--count --raw` / `--count-distinct --raw`: emit the bare integer
    ///   count (no `{"count":...}` / `{"count_distinct":...,"field":...}`
    ///   wrapping).
    /// - `--pluck f --raw` (N=1): emit the bare plucked value (strings
    ///   unquoted, numbers/bools bare).
    /// - `--pluck f --raw` (N != 1): errors.
    /// - `--pluck f --raw --lines`: one bare value per line (composes
    ///   with the streaming Pluck path).
    /// - `--count-by --raw` / `--group-by --raw`: rejected — the output is
    ///   a map, not a scalar; `--raw` has no well-defined conversion.
    #[arg(
        long = "raw",
        help = "Emit bare scalar (no JSON quoting) for --count/--count-distinct/single --pluck. With --lines + --pluck: bare value per line. Rejected on --count-by/--group-by."
    )]
    pub(crate) raw: bool,
}

impl QueryArgs {
    /// Trivial field-copy adapter from the two clap-derive types
    /// (`QueryArgs` + `LegacyShortcuts`) into the POD `QueryInput` that
    /// `query.rs` owns. A method on the clap type rather than a free
    /// function elsewhere, so the conversion is reachable from every verb
    /// group without any of them importing `cli::dispatch`, and `query.rs`
    /// stays free of any `use crate::cli` import — the dependency runs
    /// cli → query only.
    ///
    /// Pure plumbing: every field either `.clone()`s the owned value off
    /// `self` (the clap-derive layer already holds the `String` /
    /// `Vec<String>` / `Option<String>`) or clones out of the
    /// `&Option<String>` references on `LegacyShortcuts`. Logic that would
    /// creep in here belongs in `Query::from_query_input` instead — the POD
    /// type's whole job is to keep this boundary a straight-line data
    /// transfer. `select`, `limit` and `lines` come from the global output
    /// options in `out`: the engine applies them before `--distinct` and
    /// after `--sort-by`/`--offset`, which a post-hoc emitter could not.
    pub(crate) fn to_query_input(
        &self,
        legacy: &LegacyShortcuts<'_>,
        out: &crate::output::OutputOpts,
    ) -> crate::query::QueryInput {
        crate::query::QueryInput {
            status: legacy.status.clone(),
            category: legacy.category.clone(),
            file: legacy.file.clone(),
            count: legacy.count,
            filters: crate::query::WhereFilters {
                where_eq: self.where_eq.clone(),
                where_not: self.where_not.clone(),
                where_in: self.where_in.clone(),
                where_has: self.where_has.clone(),
                where_missing: self.where_missing.clone(),
                where_gt: self.where_gt.clone(),
                where_gte: self.where_gte.clone(),
                where_lt: self.where_lt.clone(),
                where_lte: self.where_lte.clone(),
                where_contains: self.where_contains.clone(),
                where_prefix: self.where_prefix.clone(),
                where_suffix: self.where_suffix.clone(),
                where_regex: self.where_regex.clone(),
            },
            grep: self.grep.clone(),
            grep_fields: self.grep_field.clone(),
            default_grep_fields: &[],
            select: out.select.clone(),
            exclude: self.exclude.clone(),
            pluck: self.pluck.clone(),
            sort_by: self.sort_by.clone(),
            limit: out.limit,
            offset: self.offset,
            distinct: self.distinct,
            group_by: self.group_by.clone(),
            count_by: self.count_by.clone(),
            count_distinct: self.count_distinct.clone(),
            ndjson: self.ndjson,
            lines: out.lines,
            raw: self.raw,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;
    use clap::{ArgMatches, Command, CommandFactory};

    use crate::cli::Cli;
    use crate::test_support::on_cli_stack;

    fn parse(line: &str) -> Result<ArgMatches, clap::Error> {
        let mut matches =
            Cli::command().try_get_matches_from(format!("tomlctl {line}").split(' '))?;
        while let Some((_, inner)) = matches.remove_subcommand() {
            matches = inner;
        }
        Ok(matches)
    }

    #[test]
    fn every_id_list_takes_commas_and_an_id_flag() {
        on_cli_stack(|| {
            for (verb, rest) in [
                ("owners remove", ""),
                ("plan request applied", " --slug s"),
                ("plan surface remove", " --slug s --milestone A"),
                ("review show", " --slug s --for report"),
                ("review triage", " --slug s --dismiss why"),
                ("review apply", " --slug s"),
                ("review schedule", " --slug s --dry-run"),
                ("review reproduce-status", " --slug s --expect gone"),
            ] {
                for (given, key) in [
                    ("A,B", "ids"),
                    ("A B", "ids"),
                    ("--id A,B", "id"),
                    ("--ids A,B", "id"),
                ] {
                    let line = format!("{verb} {given}{rest}");
                    let matches = parse(&line).unwrap_or_else(|e| panic!("{line}: {e}"));
                    let ids: Vec<&String> = matches.get_many(key).expect(&line).collect();
                    assert_eq!(ids, ["A", "B"], "{line}");
                }
                let bare = parse(&format!("{verb}{rest}")).unwrap_err();
                assert_eq!(bare.kind(), ErrorKind::MissingRequiredArgument, "{verb}");
            }
        });
    }

    #[test]
    fn a_flag_in_place_of_the_ids_excludes_both_spellings() {
        on_cli_stack(|| {
            for line in [
                "review schedule --slug s --dry-run --all",
                "review reproduce-status --slug s --expect gone --flow f --milestone A",
            ] {
                assert!(parse(line).is_ok(), "{line}");
                for ids in ["F1", "--id F1"] {
                    let err = parse(&format!("{line} {ids}")).unwrap_err();
                    assert_eq!(err.kind(), ErrorKind::ArgumentConflict, "{line} {ids}");
                }
            }
        });
    }

    #[test]
    fn json_set_help_says_what_its_payload_takes() {
        let help = on_cli_stack(|| {
            let mut cli = Cli::command();
            let set = cli
                .find_subcommand_mut("json")
                .and_then(|json| json.find_subcommand_mut("set"))
                .expect("`json set` is a verb");
            let arg = set.get_arguments().find(|a| a.get_id() == "json");
            arg.and_then(|a| a.get_help()).map(ToString::to_string)
        })
        .expect("`json set --json` has help");
        for part in ["JSON", "`-`", "`@<path>`"] {
            assert!(help.contains(part), "{part} is missing from: {help}");
        }
    }

    #[test]
    fn every_payload_flag_names_its_sources_alike() {
        fn walk(command: &Command, path: &str, seen: &mut usize) {
            for arg in command.get_arguments() {
                let sources = match arg.get_long() {
                    Some("ndjson") => ndjson_source!(""),
                    Some("json") => json_payload!(""),
                    _ => continue,
                };
                if !arg.get_action().takes_values() {
                    continue;
                }
                let help = arg.get_help().map(ToString::to_string).unwrap_or_default();
                assert!(help.ends_with(sources), "{path}: {help}");
                *seen += 1;
            }
            for inner in command.get_subcommands() {
                walk(inner, &format!("{path} {}", inner.get_name()), seen);
            }
        }
        on_cli_stack(|| {
            let mut seen = 0;
            walk(&Cli::command(), "tomlctl", &mut seen);
            assert!(seen > 0, "no payload flag was found");
        });
    }
}
