//! Fenced-code tracking for a line-by-line scan over a markdown document.

/// Fenced-block tracker for a line-by-line scan, so every scanner over a plan
/// agrees on which lines can be a heading.
#[derive(Debug, Default)]
pub(crate) struct FenceState {
    open: Option<(char, usize)>,
}

impl FenceState {
    /// Advances over one line and reports whether it is fenced — true for the
    /// opening and closing markers too, neither of which is ever a heading.
    pub(crate) fn consume(&mut self, line: &str) -> bool {
        match self.open {
            Some((marker, width)) => {
                if closes_fence(line, marker, width) {
                    self.open = None;
                }
                true
            }
            None => match opens_fence(line) {
                Some((marker, width, _)) => {
                    self.open = Some((marker, width));
                    true
                }
                None => false,
            },
        }
    }
}

/// An opening fence at any indent, so one inside a nested list counts: its
/// marker, its width and its info string.
pub(crate) fn opens_fence(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = line.trim_start();
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let width = trimmed.chars().take_while(|&c| c == marker).count();
    if width < 3 {
        return None;
    }
    let info = trimmed[width..].trim();
    // A backtick fence's info string may not itself contain a backtick.
    if marker == '`' && info.contains('`') {
        return None;
    }
    Some((marker, width, info))
}

pub(crate) fn closes_fence(line: &str, marker: char, width: usize) -> bool {
    let trimmed = line.trim_start();
    let run = trimmed.chars().take_while(|&c| c == marker).count();
    run >= width && trimmed[run..].trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fenced(src: &str) -> Vec<bool> {
        let mut fence = FenceState::default();
        src.lines().map(|line| fence.consume(line)).collect()
    }

    #[test]
    fn markers_and_content_of_a_fence_are_fenced() {
        let src = "## Alpha\n```toml\n## X = 1\n```\n## Beta\n";
        assert_eq!(fenced(src), [false, true, true, true, false]);
    }

    #[test]
    fn tilde_fence_ignores_a_backtick_line() {
        let src = "## A\n~~~\n## X\n```\n~~~\n## B\n";
        assert_eq!(fenced(src), [false, true, true, true, true, false]);
    }

    #[test]
    fn a_shorter_run_does_not_close_a_wider_fence() {
        let src = "````\n```\n````\nafter\n";
        assert_eq!(fenced(src), [true, true, true, false]);
    }

    #[test]
    fn a_backtick_in_the_info_string_opens_no_fence() {
        assert_eq!(fenced("``` a`b\n## H\n"), [false, false]);
    }
}
