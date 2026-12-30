//! The `capture` verb group.

use clap::Subcommand;
use std::path::PathBuf;

/// `capture` subcommand cluster, dispatched by `crate::capture::dispatch`.
#[derive(Subcommand)]
pub(crate) enum CaptureOp {
    /// Judge a capture directory and print `{ok, states, faults, breaks,
    /// evidence}`: what is wrong with the capture, what is wrong with the
    /// screen, and what is only told. The fixtures `[[shapes]]` of
    /// `.claude/ui-capture.toml` names are compared with real data too. Exits 1
    /// when `faults` or `breaks` holds anything; writes nothing.
    Check(CaptureCheckArgs),
}

#[derive(clap::Args)]
pub(crate) struct CaptureCheckArgs {
    /// The directory the capture command wrote its `--out` to; a relative
    /// path is taken from the repo root.
    #[arg(long, value_name = "DIR")]
    pub(crate) dir: PathBuf,
    /// A state that must be there, and the only ones judged beside those of
    /// `--must-fit`; repeatable. Without it, every picture and grid found is
    /// judged.
    #[arg(long, value_name = "NAME")]
    pub(crate) state: Vec<String>,
    /// A state that must be there and must fit its window without scrolling,
    /// whatever `capture.json` says of it; repeatable.
    #[arg(long = "must-fit", value_name = "NAME")]
    pub(crate) must_fit: Vec<String>,
    /// An earlier capture directory to compare with, a relative path taken from
    /// the repo root. The report then lists as `unchanged` each state judged
    /// that looks the same there: an equal grid and geometry, and a picture that
    /// differs in nothing a person would see.
    #[arg(long, value_name = "DIR")]
    pub(crate) against: Option<PathBuf>,
}
