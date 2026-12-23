# unicode

## Emoji are East Asian Wide, except the flag letters

The characters that are emoji by default are all East Asian Wide, so each takes two cells of a terminal grid. The flag letters `1F1E6..1F1FF` are the exception.

- url: https://www.unicode.org/Public/16.0.0/ucd/emoji/emoji-data.txt
- how_verified: the wide ranges were computed with Python's `unicodedata` 16.0.0 (`east_asian_width` W or F); the first 90 `Emoji_Presentation` lines of the file, up to `1F414`, were read against them, the rest were not
- fetched_at: 2026-12-23
- version: Unicode 16.0
- from: ui-design-path task 6
