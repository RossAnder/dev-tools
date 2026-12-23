//! The `design` verb group.

use clap::Subcommand;

/// `design` subcommand cluster, dispatched by `crate::design::dispatch`. Every
/// op reads `.claude/design.toml` under the repo root and writes nothing.
#[derive(Subcommand)]
pub(crate) enum DesignOp {
    /// Print `{declared, grade, area, reason, declaration}`: the grade that
    /// holds, the area it came from (`null` for the project's own), why, and the
    /// whole declaration. A project with no `.claude/design.toml` prints
    /// `{"declared": false}` and exits 0.
    Show {
        #[arg(
            long,
            value_name = "PATH",
            help = "A repo-relative file, folder or glob the grade is asked for; repeatable. The area with the longest glob matching any of them holds; without it, the project's own grade does"
        )]
        path: Vec<String>,
    },

    /// Print the passages asked for as `passages`, and with `--outline` the name
    /// and size of every one as `outline`. A passage starts at a heading, a
    /// numbered item or a line opening in bold and is named by its opening
    /// words. One over 12 KB is cut, with `left_out` in bytes and the names
    /// `inside` it.
    #[command(group(clap::ArgGroup::new("asked").required(true).multiple(true).args(["outline", "core", "opens"])))]
    Passages {
        #[arg(
            long,
            help = "List the name, kind and size of every passage of each document"
        )]
        outline: bool,
        #[arg(
            long,
            help = "Print the passages the declaration names in `core`, before those of `--opens`"
        )]
        core: bool,
        #[arg(
            long,
            value_name = "TEXT",
            help = "Print the passage opening with these words; repeatable. Case, Markdown marks and runs of space are ignored. A name opening several is refused with the candidates listed, unless it is the whole heading, item or bold opening of exactly one"
        )]
        opens: Vec<String>,
    },

    /// Print `{looks, not_read, warnings}`: each literal colour, size or radius
    /// outside the declared token files and shared parts as `{path, line, kind,
    /// text}`. A report, which exits 0 whatever it finds. A line carrying
    /// `design-ok` is passed over.
    Looks {
        #[arg(
            long,
            value_name = "PATH",
            help = "A repo-relative file, folder or glob to look in; repeatable. The files under it of a kind that is not read are counted by ending in `not_read`. Without it, the whole project is looked through and nothing counted"
        )]
        path: Vec<String>,
    },

    /// Print `{ok, declared, problems, warnings}` and exit 1 when the declaration
    /// names a document, token file or passage that is not there, a passage name
    /// means several, an area's glob matches no file, or the document's
    /// "Choosing a part" table and the files matching `parts` differ. A document
    /// with no such table is a warning. A project with no declaration passes.
    Check,
}
