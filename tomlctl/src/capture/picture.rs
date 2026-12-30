//! Whether two pictures of one screen differ in anything a person would see.
//!
//! A browser that draws a screen again moves a few pixels on its rounded
//! corners. The limits lie between that and the smallest changes of a look that
//! were tried, both measured on 2026-12-30 at 1280x800 in headless Chromium:
//!
//! - Drawn again: up to 273 pixels in patches of up to 15, five of them by more
//!   than 2 shades and none by more than 17.
//! - Changed: one shade of a 6-pixel dot is a patch of 28 and one of a text
//!   colour a patch of 32; half a pixel of corner radius moves 240 pixels by
//!   more than 2 shades, and a comma for a full stop 11, by up to 144.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use png::{Decoder, OutputInfo, Transformations};

/// The shades of 255, in a pixel's most changed channel, that any number of
/// pixels may differ by.
const FAINT: u8 = 2;
/// How many pixels may differ by more than [`FAINT`], and by how much.
const MAX_STRONGER: usize = 8;
const MAX_SHADES: u8 = 32;
/// The most differing pixels that may touch each other, corners included.
const MAX_PATCH: usize = 20;

/// A difference nobody would see: how many pixels differ, none for the same
/// picture, and by how many shades of 255 at most.
pub(super) struct Unseen {
    pub(super) pixels: usize,
    pub(super) shades: u8,
}

/// `None` when a person could see the difference, and when either file cannot be
/// read as a picture.
pub(super) fn unseen_difference(now: &Path, then: &Path) -> Option<Unseen> {
    let (now, then) = (fs::read(now).ok()?, fs::read(then).ok()?);
    if now == then {
        return Some(Unseen {
            pixels: 0,
            shades: 0,
        });
    }
    let ((frame, now), (earlier, then)) = (decode(&now)?, decode(&then)?);
    if frame != earlier {
        return None;
    }
    let channels = frame.color_type.samples();
    let mut differs = Vec::with_capacity(now.len() / channels);
    let (mut stronger, mut shades) = (0, 0);
    for (a, b) in now.chunks_exact(channels).zip(then.chunks_exact(channels)) {
        let by = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max()?;
        stronger += usize::from(by > FAINT);
        shades = shades.max(by);
        if stronger > MAX_STRONGER || shades > MAX_SHADES {
            return None;
        }
        differs.push(by > 0);
    }
    let pixels = differs.iter().filter(|differs| **differs).count();
    has_small_patches(differs, usize::try_from(frame.width).ok()?)
        .then_some(Unseen { pixels, shades })
}

fn decode(file: &[u8]) -> Option<(OutputInfo, Vec<u8>)> {
    let mut decoder = Decoder::new(Cursor::new(file));
    decoder.set_transformations(Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut pixels).ok()?;
    Some((frame, pixels))
}

/// Whether no patch of the pixels set in `differs`, rows of `width`, is larger
/// than [`MAX_PATCH`].
fn has_small_patches(mut differs: Vec<bool>, width: usize) -> bool {
    let height = differs.len() / width;
    let mut reached = Vec::new();
    for start in 0..differs.len() {
        if !std::mem::take(&mut differs[start]) {
            continue;
        }
        reached.push(start);
        let mut size = 0;
        while let Some(at) = reached.pop() {
            size += 1;
            if size > MAX_PATCH {
                return false;
            }
            let (x, y) = (at % width, at / width);
            for row in y.saturating_sub(1)..(y + 2).min(height) {
                for column in x.saturating_sub(1)..(x + 2).min(width) {
                    let next = row * width + column;
                    if std::mem::take(&mut differs[next]) {
                        reached.push(next);
                    }
                }
            }
        }
    }
    true
}
