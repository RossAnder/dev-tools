//! The short number formats every view shares: token counts and durations.

use super::text_width;
use crate::model::plan::Usage;
use crate::rollup::{self, Tokens};

/// `n` as `999`, `1.3k` or `2.3M`, rounded half up to one decimal without floats.
pub(crate) fn count(n: u64) -> String {
    if n < 1000 {
        n.to_string()
    } else if n < 999_950 {
        let tenths = (n + 50) / 100;
        format!("{}.{}k", tenths / 10, tenths % 10)
    } else {
        let tenths = (n + 50_000) / 100_000;
        format!("{}.{}M", tenths / 10, tenths % 10)
    }
}

/// `seconds` in its two largest units: `42s`, `58m00s`, `3h05m`, `2d01h`.
pub(crate) fn duration(seconds: u64) -> String {
    let (d, h, m, s) = (
        seconds / 86_400,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60,
    );
    if d > 0 {
        format!("{d}d{h:02}h")
    } else if h > 0 {
        format!("{h}h{m:02}m")
    } else if m > 0 {
        format!("{m}m{s:02}s")
    } else {
        format!("{s}s")
    }
}

/// The tokens an agent's work cost beyond re-reading cached context: fresh input, cache
/// writes and output. Cache reads are left out, since they re-read context already paid
/// for, at about a tenth of the input price, and would otherwise swamp the figure.
pub(crate) fn work(usage: &Usage) -> u64 {
    usage.input + usage.cache_write + usage.output
}

/// `12.3k tok`, and with room `12.3k tok · in 9.1k · out 3.2k · cache 140.0k`, where `in`
/// is fresh input plus cache writes and `cache` the cache reads; ` partial` follows the
/// headline when some counted agents have no usage. Never wider than `width` unless the
/// headline alone is.
pub(crate) fn tokens(usage: &Usage, state: Tokens, width: usize) -> String {
    if state == Tokens::NotRecorded {
        return "tokens not recorded".to_owned();
    }
    let mut head = format!("{} tok", count(work(usage)));
    if state == Tokens::Partial {
        head.push_str(" partial");
    }
    let full = format!(
        "{head} · in {} · out {} · cache {}",
        count(usage.input + usage.cache_write),
        count(usage.output),
        count(usage.cache_read)
    );
    if text_width(&full) <= width {
        full
    } else {
        head
    }
}

/// [`tokens`] for a rollup row.
pub(crate) fn row_tokens(row: &rollup::Row, width: usize) -> String {
    tokens(&row.usage, row.tokens, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_rounds_to_one_decimal_in_k_and_m() {
        assert_eq!(count(999), "999");
        assert_eq!(count(1_250), "1.3k");
        assert_eq!(count(61_872), "61.9k");
        assert_eq!(count(999_949), "999.9k");
        assert_eq!(count(999_950), "1.0M");
        assert_eq!(count(2_340_000), "2.3M");
    }

    #[test]
    fn duration_keeps_the_two_largest_units() {
        assert_eq!(duration(42), "42s");
        assert_eq!(duration(3_480), "58m00s");
        assert_eq!(duration(3 * 3600 + 5 * 60), "3h05m");
        assert_eq!(duration(2 * 86_400 + 3600), "2d01h");
    }

    fn usage() -> Usage {
        Usage {
            input: 1_000,
            cache_write: 2_000,
            cache_read: 140_000,
            output: 500,
            turns: 3,
        }
    }

    #[test]
    fn the_headline_leaves_cache_reads_out_and_a_wide_cell_splits_it() {
        let u = usage();
        assert_eq!(work(&u), 3_500);
        let full = "3.5k tok · in 3.0k · out 500 · cache 140.0k";
        assert_eq!(tokens(&u, Tokens::Recorded, 80), full);
        assert_eq!(tokens(&u, Tokens::Recorded, text_width(full)), full);
        assert_eq!(
            tokens(&u, Tokens::Recorded, text_width(full) - 1),
            "3.5k tok"
        );
        assert_eq!(tokens(&u, Tokens::Partial, 0), "3.5k tok partial");
        assert_eq!(tokens(&u, Tokens::NotRecorded, 80), "tokens not recorded");
    }
}
