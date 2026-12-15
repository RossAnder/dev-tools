//! User configuration, its defaults, and the orientation, split, density and view-kind
//! enums shared across views.
//!
//! Shape thresholds compare aspect ratios in pixels, not cells: a cell is roughly twice
//! as tall as it is wide, by a factor that depends on the font. The runtime measures it
//! when the terminal reports its pixel size and falls back to `cell_aspect`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::theme::sets::ThemeSet;

/// The axis layers are laid out along, once `auto` has been resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Orientation {
    Vertical,
    Horizontal,
}

impl Orientation {
    pub(crate) fn flip(self) -> Self {
        match self {
            Orientation::Vertical => Orientation::Horizontal,
            Orientation::Horizontal => Orientation::Vertical,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Orientation::Vertical => "vertical",
            Orientation::Horizontal => "horizontal",
        }
    }
}

/// The configured orientation, before it meets a terminal size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OrientationPref {
    Auto,
    Fixed(Orientation),
}

impl OrientationPref {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(OrientationPref::Auto),
            "vertical" => Some(OrientationPref::Fixed(Orientation::Vertical)),
            "horizontal" => Some(OrientationPref::Fixed(Orientation::Horizontal)),
            _ => None,
        }
    }

    /// `Auto` goes horizontal when the area's pixel [`aspect`] is at least `threshold`.
    pub(crate) fn resolve(self, aspect: f64, threshold: f64) -> Orientation {
        match self {
            OrientationPref::Fixed(o) => o,
            OrientationPref::Auto if aspect >= threshold => Orientation::Horizontal,
            OrientationPref::Auto => Orientation::Vertical,
        }
    }
}

/// Width over height, in pixels, of `width` x `height` cells that are each `cell_aspect`
/// times as tall as they are wide. No height counts as very wide.
pub(crate) fn aspect(width: u16, height: u16, cell_aspect: f64) -> f64 {
    if height == 0 {
        return f64::INFINITY;
    }
    f64::from(width) / (f64::from(height) * cell_aspect)
}

/// Where docked panels sit relative to the view, once `auto` has been resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Split {
    Beside,
    Below,
}

impl Split {
    pub(crate) fn flip(self) -> Self {
        match self {
            Split::Beside => Split::Below,
            Split::Below => Split::Beside,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Split::Beside => "beside",
            Split::Below => "below",
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "beside" => Some(Split::Beside),
            "below" => Some(Split::Below),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SplitPref {
    Auto,
    Fixed(Split),
}

/// How far past the threshold, as a factor either way, the aspect must move before
/// `auto` changes its mind, so a pane resized near the threshold does not flicker.
const SPLIT_BAND: f64 = 1.1;

impl SplitPref {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(SplitPref::Auto),
            other => Split::parse(other).map(SplitPref::Fixed),
        }
    }

    /// `Auto` puts panels beside a landscape body and below a portrait one, keeping
    /// `previous` while the aspect is within [`SPLIT_BAND`] of `threshold`.
    pub(crate) fn resolve(self, aspect: f64, threshold: f64, previous: Option<Split>) -> Split {
        match self {
            SplitPref::Fixed(s) => s,
            SplitPref::Auto if aspect >= threshold * SPLIT_BAND => Split::Beside,
            SplitPref::Auto if aspect <= threshold / SPLIT_BAND => Split::Below,
            SplitPref::Auto => previous.unwrap_or(if aspect >= threshold {
                Split::Beside
            } else {
                Split::Below
            }),
        }
    }
}

/// How the body is shared once `auto` has met a terminal width: `Compact` gives the view
/// the whole body and opens panels as modals, `Comfortable` docks them beside or below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Density {
    Compact,
    Comfortable,
}

impl Density {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Density::Compact => "compact",
            Density::Comfortable => "comfortable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DensityPref {
    Auto,
    Fixed(Density),
}

impl DensityPref {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(DensityPref::Auto),
            "compact" => Some(DensityPref::Fixed(Density::Compact)),
            "comfortable" => Some(DensityPref::Fixed(Density::Comfortable)),
            _ => None,
        }
    }

    /// `Auto` is compact while `width < compact_below`, in cells.
    pub(crate) fn resolve(self, width: u16, compact_below: u16) -> Density {
        match self {
            DensityPref::Fixed(d) => d,
            DensityPref::Auto if width < compact_below => Density::Compact,
            DensityPref::Auto => Density::Comfortable,
        }
    }

    /// Auto, then compact, then comfortable, then auto again.
    pub(crate) fn next(self) -> Self {
        match self {
            DensityPref::Auto => DensityPref::Fixed(Density::Compact),
            DensityPref::Fixed(Density::Compact) => DensityPref::Fixed(Density::Comfortable),
            DensityPref::Fixed(Density::Comfortable) => DensityPref::Auto,
        }
    }
}

/// Bounds of the docked panel's share of the body, in percent.
pub(crate) const PANEL_PERCENT_RANGE: std::ops::RangeInclusive<u16> = 20..=70;
/// Bounds of a horizontal layers column, in cells; the low end is the narrowest that
/// still shows a status, an id and a few characters of title.
pub(crate) const COLUMN_RANGE: std::ops::RangeInclusive<u16> = 18..=120;
/// Bounds of the polling interval, in milliseconds.
pub(crate) const POLL_MS_RANGE: std::ops::RangeInclusive<u64> = 50..=10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ViewKind {
    Layers,
    Ego,
    Diagram,
}

impl ViewKind {
    const ALL: [ViewKind; 3] = [ViewKind::Layers, ViewKind::Ego, ViewKind::Diagram];

    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "layers" => Some(ViewKind::Layers),
            "ego" => Some(ViewKind::Ego),
            "diagram" => Some(ViewKind::Diagram),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ViewKind::Layers => "layers",
            ViewKind::Ego => "ego",
            ViewKind::Diagram => "diagram",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|&v| v == self).unwrap_or(0)
    }

    pub(crate) fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub(crate) fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// A column of an item surface's rows, in the order `item_columns` lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ItemColumn {
    Status,
    Id,
    /// A finding's severity, or a backlog item's kind.
    Kind,
    /// What a backlog item needs next, `unsorted` until someone has sorted it.
    Need,
    /// Takes the width the other columns leave.
    Summary,
    /// A finding's `file:line`, a plan-review section or a backlog area, in a
    /// fixed-width column.
    Area,
    /// A backlog item's pickup tier.
    Tier,
    /// A backlog item's place in the focus queue, shown `#k`.
    Rank,
}

impl ItemColumn {
    pub(crate) const ALL: [ItemColumn; 8] = [
        ItemColumn::Status,
        ItemColumn::Id,
        ItemColumn::Kind,
        ItemColumn::Need,
        ItemColumn::Summary,
        ItemColumn::Area,
        ItemColumn::Tier,
        ItemColumn::Rank,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ItemColumn::Status => "status",
            ItemColumn::Id => "id",
            ItemColumn::Kind => "kind",
            ItemColumn::Need => "need",
            ItemColumn::Summary => "summary",
            ItemColumn::Area => "area",
            ItemColumn::Tier => "tier",
            ItemColumn::Rank => "rank",
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column| column.as_str() == s)
    }
}

/// How much of the footer's key hints is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HintMode {
    Short,
    Full,
    Hidden,
}

impl HintMode {
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "short" => Some(HintMode::Short),
            "full" => Some(HintMode::Full),
            "hidden" => Some(HintMode::Hidden),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            HintMode::Short => "short",
            HintMode::Full => "full",
            HintMode::Hidden => "hidden",
        }
    }

    /// Short, then full, then hidden, then short again.
    pub(crate) fn next(self) -> Self {
        match self {
            HintMode::Short => HintMode::Full,
            HintMode::Full => HintMode::Hidden,
            HintMode::Hidden => HintMode::Short,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Config {
    pub(crate) orientation: OrientationPref,
    /// Pixel aspect at or above which `auto` lays layers out horizontally.
    pub(crate) orientation_threshold: f64,
    pub(crate) panel_split: SplitPref,
    /// Pixel aspect around which `auto` moves docked panels between below and beside.
    pub(crate) panel_split_threshold: f64,
    /// A cell's height over its width, for when the terminal does not report pixels.
    pub(crate) cell_aspect: f64,
    pub(crate) split_threshold: f64,
    pub(crate) pane_ratio: f64,
    pub(crate) poll_ms: u64,
    pub(crate) default_view: ViewKind,
    /// A `running` agent whose transcript is untouched this long is shown stale.
    pub(crate) stale_after_s: u64,
    pub(crate) density: DensityPref,
    /// Terminal width in cells below which `auto` density is compact.
    pub(crate) compact_below: u16,
    /// The docked panel's starting share of the body, within [`PANEL_PERCENT_RANGE`].
    pub(crate) panel_percent: u16,
    /// Widest a horizontal layers column grows to fit its titles, within [`COLUMN_RANGE`].
    pub(crate) column_max: u16,
    /// Mouse capture blocks the terminal's own text selection while glimpse runs.
    pub(crate) mouse: bool,
    /// The columns an item row shows, in order; never empty and never repeating one.
    pub(crate) item_columns: Vec<ItemColumn>,
    /// How much of the footer's key hints starts shown.
    pub(crate) hints: HintMode,
    /// Theme token overrides, already checked by [`crate::theme::validate`].
    pub(crate) theme: HashMap<String, String>,
    /// The theme set `[theme] base` or `--theme` names.
    pub(crate) theme_base: Option<ThemeChoice>,
    /// Token overrides from `[theme.<set>]` subtables, keyed by set name and already checked.
    pub(crate) theme_sets: HashMap<String, HashMap<String, String>>,
    /// Set from the environment by [`Config::load`], never from the file.
    pub(crate) no_color: bool,
}

/// Where a chosen base set came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ThemeChoice {
    /// `[theme] base` in the config file.
    File(&'static ThemeSet),
    /// `--theme`, which also keeps a saved set from replacing it.
    Flag(&'static ThemeSet),
}

impl ThemeChoice {
    pub(crate) fn set(self) -> &'static ThemeSet {
        match self {
            ThemeChoice::File(set) | ThemeChoice::Flag(set) => set,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            orientation: OrientationPref::Auto,
            orientation_threshold: 0.9,
            panel_split: SplitPref::Auto,
            panel_split_threshold: 1.0,
            cell_aspect: 2.2,
            split_threshold: 2.2,
            pane_ratio: 0.4,
            poll_ms: 500,
            default_view: ViewKind::Layers,
            stale_after_s: 300,
            density: DensityPref::Auto,
            compact_below: 90,
            panel_percent: 40,
            column_max: 40,
            mouse: true,
            item_columns: ItemColumn::ALL.to_vec(),
            hints: HintMode::Short,
            theme: HashMap::new(),
            theme_base: None,
            theme_sets: HashMap::new(),
            no_color: false,
        }
    }
}

impl Config {
    /// Keys absent from `text` keep their defaults. An unknown key, a wrong type or an
    /// out-of-range value is an error, so a typo is reported rather than silently ignored.
    pub(crate) fn parse(text: &str) -> Result<Config, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut cfg = Config::default();
        for (key, value) in &table {
            match key.as_str() {
                "orientation" => {
                    cfg.orientation =
                        OrientationPref::parse(str_value(key, value)?).ok_or_else(|| {
                            "`orientation` must be auto, vertical or horizontal".to_string()
                        })?;
                }
                "orientation_threshold" => {
                    cfg.orientation_threshold = positive_float(key, value)?;
                }
                "panel_split" => {
                    cfg.panel_split = SplitPref::parse(str_value(key, value)?)
                        .ok_or_else(|| "`panel_split` must be auto, beside or below".to_string())?;
                }
                "panel_split_threshold" => {
                    cfg.panel_split_threshold = positive_float(key, value)?;
                }
                "cell_aspect" => cfg.cell_aspect = positive_float(key, value)?,
                "theme" => {
                    let theme = theme_table(value)?;
                    cfg.theme = theme.tokens;
                    cfg.theme_base = theme.base.map(ThemeChoice::File);
                    cfg.theme_sets = theme.sets;
                }
                "split_threshold" => cfg.split_threshold = positive_float(key, value)?,
                "pane_ratio" => {
                    let r = positive_float(key, value)?;
                    if r >= 1.0 {
                        return Err("`pane_ratio` must be between 0 and 1".to_string());
                    }
                    cfg.pane_ratio = r;
                }
                "poll_ms" => {
                    let ms = positive_int(key, value)?;
                    if !POLL_MS_RANGE.contains(&ms) {
                        return Err(format!(
                            "`poll_ms` must be between {} and {}",
                            POLL_MS_RANGE.start(),
                            POLL_MS_RANGE.end()
                        ));
                    }
                    cfg.poll_ms = ms;
                }
                "default_view" => {
                    cfg.default_view =
                        ViewKind::parse(str_value(key, value)?).ok_or_else(|| {
                            "`default_view` must be layers, ego or diagram".to_string()
                        })?;
                }
                "stale_after_s" => cfg.stale_after_s = positive_int(key, value)?,
                "density" => {
                    cfg.density = DensityPref::parse(str_value(key, value)?).ok_or_else(|| {
                        "`density` must be auto, compact or comfortable".to_string()
                    })?;
                }
                "compact_below" => cfg.compact_below = int_in(key, value, 1..=u16::MAX)?,
                "panel_percent" => cfg.panel_percent = int_in(key, value, PANEL_PERCENT_RANGE)?,
                "column_max" => cfg.column_max = int_in(key, value, COLUMN_RANGE)?,
                "mouse" => {
                    cfg.mouse = value
                        .as_bool()
                        .ok_or_else(|| "`mouse` must be true or false".to_string())?;
                }
                "item_columns" => cfg.item_columns = item_columns(value)?,
                "hints" => {
                    cfg.hints = HintMode::parse(str_value(key, value)?)
                        .ok_or_else(|| "`hints` must be short, full or hidden".to_string())?;
                }
                other => return Err(format!("unknown key `{other}`")),
            }
        }
        Ok(cfg)
    }

    /// A missing file yields the defaults silently; an unreadable or malformed one yields the
    /// defaults plus a warning for the header.
    pub(crate) fn load_from(path: &Path) -> (Config, Option<String>) {
        match std::fs::read_to_string(path) {
            Ok(text) => match Config::parse(&text) {
                Ok(cfg) => (cfg, None),
                Err(e) => (
                    Config::default(),
                    Some(format!("{}: {e} (using defaults)", path.display())),
                ),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Config::default(), None),
            Err(e) => (
                Config::default(),
                Some(format!("{}: {e} (using defaults)", path.display())),
            ),
        }
    }

    /// Also reads `NO_COLOR`, which drops every theme colour when set and non-empty.
    pub(crate) fn load() -> (Config, Option<String>) {
        let (mut cfg, warning) = match config_path() {
            Some(path) => Config::load_from(&path),
            None => (Config::default(), None),
        };
        cfg.no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        (cfg, warning)
    }

    /// The set the run starts on, before any saved choice.
    pub(crate) fn theme_set(&self) -> &'static ThemeSet {
        crate::theme::sets::starting(self.theme_base.map(ThemeChoice::set), self.no_color)
    }

    /// `--theme` or `NO_COLOR` chose the set, so neither a saved set replaces it nor is
    /// it saved.
    pub(crate) fn keeps_theme(&self) -> bool {
        self.no_color || matches!(self.theme_base, Some(ThemeChoice::Flag(_)))
    }
}

/// The parsed `[theme]` table: flat token overrides, the base set and per-set overrides.
struct ThemeTable {
    tokens: HashMap<String, String>,
    base: Option<&'static ThemeSet>,
    sets: HashMap<String, HashMap<String, String>>,
}

fn theme_table(value: &toml::Value) -> Result<ThemeTable, String> {
    let table = value
        .as_table()
        .ok_or_else(|| "`theme` must be a table".to_string())?;
    let mut out = ThemeTable {
        tokens: HashMap::new(),
        base: None,
        sets: HashMap::new(),
    };
    for (token, value) in table {
        if token == "base" {
            let name = value
                .as_str()
                .ok_or_else(|| "`theme.base` must be a string".to_string())?;
            out.base = Some(known_set(name, "`theme.base`")?);
        } else if let Some(sub) = value.as_table() {
            known_set(token, &format!("`[theme.{token}]`"))?;
            let mut tokens = HashMap::new();
            for (name, value) in sub {
                let v = value.as_str().ok_or_else(|| {
                    format!("theme token `{name}` in `[theme.{token}]` must be a string")
                })?;
                tokens.insert(name.clone(), v.to_string());
            }
            crate::theme::validate(&tokens).map_err(|e| format!("`[theme.{token}]`: {e}"))?;
            out.sets.insert(token.clone(), tokens);
        } else {
            let v = value
                .as_str()
                .ok_or_else(|| format!("theme token `{token}` must be a string"))?;
            out.tokens.insert(token.clone(), v.to_string());
        }
    }
    crate::theme::validate(&out.tokens)?;
    Ok(out)
}

/// `form` names where the set was given, `theme.base` or a `[theme.<set>]` subtable.
fn known_set(name: &str, form: &str) -> Result<&'static ThemeSet, String> {
    crate::theme::sets::by_name(name).ok_or_else(|| {
        format!(
            "{form}: unknown theme set `{name}`: expected one of {}",
            crate::theme::sets::names()
        )
    })
}

/// Column names a retired surface filled, still accepted in `item_columns` so an
/// older config parses, and dropped.
const RETIRED_ITEM_COLUMNS: [&str; 2] = ["category", "effort"];

fn item_columns(value: &toml::Value) -> Result<Vec<ItemColumn>, String> {
    let names: Vec<&str> = ItemColumn::ALL.iter().map(|c| c.as_str()).collect();
    let must = || {
        format!(
            "`item_columns` must list column names: {}",
            names.join(", ")
        )
    };
    let array = value.as_array().ok_or_else(must)?;
    let mut columns = Vec::with_capacity(array.len());
    for entry in array {
        let name = entry.as_str().ok_or_else(must)?;
        if RETIRED_ITEM_COLUMNS.contains(&name) {
            continue;
        }
        let column = ItemColumn::parse(name)
            .ok_or_else(|| format!("`item_columns`: unknown column `{name}`; {}", must()))?;
        if columns.contains(&column) {
            return Err(format!("`item_columns` lists `{name}` twice"));
        }
        columns.push(column);
    }
    if columns.is_empty() {
        return Err("`item_columns` must name at least one column".to_string());
    }
    Ok(columns)
}

fn str_value<'a>(key: &str, value: &'a toml::Value) -> Result<&'a str, String> {
    value
        .as_str()
        .ok_or_else(|| format!("`{key}` must be a string"))
}

/// Accepts an integer too, so `orientation_threshold = 2` is not a type error.
fn positive_float(key: &str, value: &toml::Value) -> Result<f64, String> {
    let v = match value {
        toml::Value::Float(f) => *f,
        toml::Value::Integer(i) => *i as f64,
        _ => return Err(format!("`{key}` must be a number")),
    };
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(format!("`{key}` must be greater than 0"))
    }
}

fn positive_int(key: &str, value: &toml::Value) -> Result<u64, String> {
    match value {
        toml::Value::Integer(i) if *i > 0 => Ok(*i as u64),
        toml::Value::Integer(_) => Err(format!("`{key}` must be greater than 0")),
        _ => Err(format!("`{key}` must be an integer")),
    }
}

fn int_in(
    key: &str,
    value: &toml::Value,
    range: std::ops::RangeInclusive<u16>,
) -> Result<u16, String> {
    match value {
        toml::Value::Integer(i) => u16::try_from(*i)
            .ok()
            .filter(|v| range.contains(v))
            .ok_or_else(|| {
                format!(
                    "`{key}` must be between {} and {}",
                    range.start(),
                    range.end()
                )
            }),
        _ => Err(format!("`{key}` must be an integer")),
    }
}

/// `GLIMPSE_CONFIG` wins when set and non-empty; otherwise the home directory is
/// `USERPROFILE`, then `HOME`, with the same set-but-empty quirk as `claude_dir_from`.
fn config_path_from(
    glimpse_config: Option<&str>,
    user_profile: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    if let Some(p) = glimpse_config.filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    Some(
        PathBuf::from(user_profile.or(home)?)
            .join(".config")
            .join("glimpse")
            .join("config.toml"),
    )
}

pub(crate) fn config_path() -> Option<PathBuf> {
    let glimpse_config = std::env::var("GLIMPSE_CONFIG").ok();
    let user_profile = std::env::var("USERPROFILE").ok();
    let home = std::env::var("HOME").ok();
    config_path_from(
        glimpse_config.as_deref(),
        user_profile.as_deref(),
        home.as_deref(),
    )
}

/// Pure over its inputs because `std::env::set_var` is `unsafe` in edition 2024.
/// `CLAUDE_CONFIG_DIR` is used verbatim and treats empty as unset; a set-but-empty
/// `USERPROFILE` still wins over `HOME`, matching the statusline's resolution.
fn claude_dir_from(
    config: Option<&str>,
    user_profile: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    if let Some(d) = config.filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    Some(PathBuf::from(user_profile.or(home)?).join(".claude"))
}

pub(crate) fn claude_dir() -> Option<PathBuf> {
    let config = std::env::var("CLAUDE_CONFIG_DIR").ok();
    let user_profile = std::env::var("USERPROFILE").ok();
    let home = std::env::var("HOME").ok();
    claude_dir_from(config.as_deref(), user_profile.as_deref(), home.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_gives_the_defaults() {
        let cfg = Config::parse("").expect("empty parses");
        assert_eq!(cfg, Config::default());
        assert_eq!(cfg.orientation, OrientationPref::Auto);
        assert_eq!(cfg.orientation_threshold, 0.9);
        assert_eq!(cfg.panel_split, SplitPref::Auto);
        assert_eq!(cfg.cell_aspect, 2.2);
        assert!(cfg.theme.is_empty());
        assert_eq!(cfg.split_threshold, 2.2);
        assert_eq!(cfg.pane_ratio, 0.4);
        assert_eq!(cfg.poll_ms, 500);
        assert_eq!(cfg.default_view, ViewKind::Layers);
        assert_eq!(cfg.stale_after_s, 300);
        assert_eq!(cfg.density, DensityPref::Auto);
        assert_eq!(cfg.compact_below, 90);
        assert_eq!(cfg.panel_percent, 40);
        assert_eq!(cfg.column_max, 40);
        assert!(cfg.mouse);
    }

    #[test]
    fn layout_keys_parse_and_reject_out_of_range_values() {
        let cfg = Config::parse(
            "density = \"comfortable\"\ncompact_below = 60\npanel_percent = 55\ncolumn_max = 30\nmouse = false\n",
        )
        .expect("layout keys parse");
        assert_eq!(cfg.density, DensityPref::Fixed(Density::Comfortable));
        assert_eq!(cfg.compact_below, 60);
        assert_eq!(cfg.panel_percent, 55);
        assert_eq!(cfg.column_max, 30);
        assert!(!cfg.mouse);
        for bad in [
            "density = \"cosy\"",
            "panel_percent = 15",
            "panel_percent = 75",
            "column_max = 10",
            "compact_below = 0",
            "mouse = 1",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn item_columns_parse_in_order_and_reject_unknown_or_repeated_names() {
        assert_eq!(Config::default().item_columns, ItemColumn::ALL);
        let cfg =
            Config::parse("item_columns = [\"status\", \"id\", \"kind\", \"summary\", \"area\"]")
                .expect("parses");
        assert_eq!(
            cfg.item_columns,
            [
                ItemColumn::Status,
                ItemColumn::Id,
                ItemColumn::Kind,
                ItemColumn::Summary,
                ItemColumn::Area
            ]
        );
        let cfg = Config::parse("item_columns = [\"id\", \"category\", \"effort\", \"summary\"]")
            .expect("retired names parse");
        assert_eq!(cfg.item_columns, [ItemColumn::Id, ItemColumn::Summary]);
        let err = Config::parse("item_columns = [\"id\", \"owner\"]").expect_err("unknown");
        assert!(err.contains("unknown column `owner`"), "{err}");
        assert!(err.contains("status, id, kind"), "names the choices: {err}");
        for bad in [
            "item_columns = []",
            "item_columns = [\"id\", \"id\"]",
            "item_columns = \"id\"",
            "item_columns = [1]",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn hints_parse_default_to_short_and_reject_unknown_values() {
        assert_eq!(Config::default().hints, HintMode::Short);
        for (text, mode) in [
            ("short", HintMode::Short),
            ("full", HintMode::Full),
            ("hidden", HintMode::Hidden),
        ] {
            let cfg = Config::parse(&format!("hints = \"{text}\"")).expect("parses");
            assert_eq!(cfg.hints, mode);
            assert_eq!(mode.as_str(), text);
        }
        let err = Config::parse("hints = \"tiny\"").expect_err("unknown value");
        assert_eq!(err, "`hints` must be short, full or hidden");
        assert!(Config::parse("hints = 1").is_err());
        assert_eq!(HintMode::Short.next(), HintMode::Full);
        assert_eq!(HintMode::Full.next(), HintMode::Hidden);
        assert_eq!(HintMode::Hidden.next(), HintMode::Short);
    }

    #[test]
    fn poll_ms_out_of_range_is_rejected() {
        for bad in ["poll_ms = 49", "poll_ms = 10001"] {
            let err = Config::parse(bad).expect_err(bad);
            assert_eq!(err, "`poll_ms` must be between 50 and 10000", "{bad:?}");
        }
        assert_eq!(Config::parse("poll_ms = 50").expect("low edge").poll_ms, 50);
        assert_eq!(
            Config::parse("poll_ms = 10000").expect("high edge").poll_ms,
            10_000
        );
        let (cfg, warning) = {
            let dir = std::env::temp_dir().join(format!("glimpse-poll-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("temp dir");
            let path = dir.join("config.toml");
            std::fs::write(&path, "pane_ratio = 0.5\npoll_ms = 20000\n").expect("write");
            let out = Config::load_from(&path);
            let _ = std::fs::remove_dir_all(&dir);
            out
        };
        assert_eq!(cfg, Config::default(), "the whole file falls back");
        assert!(warning.expect("warns").contains("poll_ms"));
    }

    #[test]
    fn auto_density_turns_compact_below_the_threshold() {
        let auto = DensityPref::Auto;
        assert_eq!(auto.resolve(89, 90), Density::Compact);
        assert_eq!(auto.resolve(90, 90), Density::Comfortable);
        let fixed = DensityPref::Fixed(Density::Comfortable);
        assert_eq!(fixed.resolve(40, 90), Density::Comfortable);
        assert_eq!(auto.next().next().next(), auto, "the cycle has three steps");
    }

    #[test]
    fn a_partial_file_overrides_only_its_keys() {
        let cfg = Config::parse(
            "orientation = \"horizontal\"\ndefault_view = \"diagram\"\norientation_threshold = 3\n",
        )
        .expect("partial parses");
        assert_eq!(
            cfg.orientation,
            OrientationPref::Fixed(Orientation::Horizontal)
        );
        assert_eq!(cfg.default_view, ViewKind::Diagram);
        assert_eq!(cfg.orientation_threshold, 3.0, "an integer is accepted");
        assert_eq!(cfg.poll_ms, 500);
    }

    #[test]
    fn malformed_or_invalid_text_is_an_error() {
        for bad in [
            "orientation = ",
            "orientation = \"diagonal\"",
            "poll_ms = \"fast\"",
            "poll_ms = 0",
            "pane_ratio = 1.5",
            "pollms = 100",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    /// glimpse reads flows in-process, so a config still naming a tomlctl binary is stale.
    #[test]
    fn the_retired_tomlctl_key_is_unknown() {
        let err = Config::parse("tomlctl = \"x\"").expect_err("the key is gone");
        assert_eq!(err, "unknown key `tomlctl`");
    }

    #[test]
    fn a_malformed_file_loads_defaults_with_a_warning() {
        let dir = std::env::temp_dir().join(format!("glimpse-config-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("config.toml");
        std::fs::write(&path, "poll_ms = [").expect("write");
        let (cfg, warning) = Config::load_from(&path);
        assert_eq!(cfg, Config::default());
        let warning = warning.expect("a malformed file warns");
        assert!(warning.contains("config.toml"), "{warning}");

        let (cfg, warning) = Config::load_from(&dir.join("absent.toml"));
        assert_eq!(cfg, Config::default());
        assert_eq!(warning, None, "a missing file is not an error");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn claude_dir_from_prefers_its_variable_then_userprofile_then_home() {
        assert_eq!(
            claude_dir_from(Some("/cfg"), Some("/up"), Some("/h")),
            Some(PathBuf::from("/cfg"))
        );
        assert_eq!(
            claude_dir_from(Some(""), Some("/up"), Some("/h")),
            Some(PathBuf::from("/up").join(".claude"))
        );
        assert_eq!(
            claude_dir_from(None, None, Some("/h")),
            Some(PathBuf::from("/h").join(".claude"))
        );
        assert_eq!(
            claude_dir_from(None, Some(""), Some("/h")),
            Some(PathBuf::from(".claude"))
        );
        assert_eq!(claude_dir_from(None, None, None), None);
    }

    #[test]
    fn config_path_from_prefers_glimpse_config_then_home() {
        assert_eq!(
            config_path_from(Some("/x.toml"), Some("/up"), None),
            Some(PathBuf::from("/x.toml"))
        );
        assert_eq!(
            config_path_from(Some(""), None, Some("/h")),
            Some(PathBuf::from("/h/.config/glimpse/config.toml"))
        );
        assert_eq!(config_path_from(None, None, None), None);
    }

    #[test]
    fn auto_orientation_turns_horizontal_at_the_threshold() {
        let auto = OrientationPref::Auto;
        assert_eq!(
            auto.resolve(aspect(80, 20, 2.0), 2.0),
            Orientation::Horizontal
        );
        assert_eq!(
            auto.resolve(aspect(79, 20, 2.0), 2.0),
            Orientation::Vertical
        );
        let fixed = OrientationPref::Fixed(Orientation::Vertical);
        assert_eq!(fixed.resolve(10.0, 2.0), Orientation::Vertical);
        assert_eq!(Orientation::Vertical.flip(), Orientation::Horizontal);
    }

    #[test]
    fn auto_split_follows_the_pixel_aspect_with_a_dead_band() {
        let auto = SplitPref::Auto;
        assert_eq!(
            auto.resolve(aspect(160, 72, 2.6), 1.0, None),
            Split::Below,
            "tall cells make a 160x72 body portrait"
        );
        assert_eq!(auto.resolve(aspect(240, 60, 2.6), 1.0, None), Split::Beside);
        assert_eq!(auto.resolve(1.05, 1.0, Some(Split::Below)), Split::Below);
        assert_eq!(auto.resolve(1.05, 1.0, Some(Split::Beside)), Split::Beside);
        assert_eq!(auto.resolve(1.05, 1.0, None), Split::Beside);
        let fixed = SplitPref::Fixed(Split::Below);
        assert_eq!(fixed.resolve(5.0, 1.0, None), Split::Below);
        assert_eq!(Split::Below.flip(), Split::Beside);
    }

    #[test]
    fn theme_overrides_parse_and_bad_tokens_are_rejected() {
        let cfg = Config::parse("[theme]\nmilestone = \"#112233\"\nsuccess = \"green\"\n")
            .expect("theme parses");
        assert_eq!(
            cfg.theme.get("milestone").map(String::as_str),
            Some("#112233")
        );
        for bad in [
            "theme = 1",
            "[theme]\nnope = \"red\"",
            "[theme]\naccent = \"not-a-colour\"",
            "[theme]\naccent = 3",
            "panel_split = \"left\"",
            "cell_aspect = 0",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?} should be rejected");
        }
        let cfg = Config::parse("panel_split = \"below\"\ncell_aspect = 2.6\n").expect("parses");
        assert_eq!(cfg.panel_split, SplitPref::Fixed(Split::Below));
        assert_eq!(cfg.cell_aspect, 2.6);
    }

    #[test]
    fn a_legacy_theme_table_leaves_the_set_fields_empty() {
        let cfg = Config::parse("[theme]\naccent = \"#112233\"\n").expect("parses");
        assert_eq!(cfg.theme.len(), 1);
        assert_eq!(cfg.theme_base, None);
        assert!(cfg.theme_sets.is_empty());
        assert!(!cfg.keeps_theme());
    }

    #[test]
    fn theme_base_and_per_set_tables_parse() {
        let cfg = Config::parse(
            "[theme]\nbase = \"ansi\"\naccent = \"red\"\n[theme.ansi]\nsuccess = \"green\"\n",
        )
        .expect("parses");
        assert_eq!(
            cfg.theme_base,
            Some(ThemeChoice::File(&crate::theme::sets::ANSI))
        );
        assert!(!cfg.keeps_theme(), "a file base yields to a saved set");
        assert_eq!(cfg.theme.get("accent").map(String::as_str), Some("red"));
        assert!(!cfg.theme.contains_key("base"));
        let ansi = cfg.theme_sets.get("ansi").expect("ansi subtable");
        assert_eq!(ansi.get("success").map(String::as_str), Some("green"));
    }

    #[test]
    fn unknown_theme_sets_and_per_set_tokens_are_rejected() {
        for bad in [
            "[theme]\nbase = \"neon\"",
            "[theme]\nbase = 1",
            "[theme.neon]\naccent = \"red\"",
            "[theme.ansi]\nnope = \"red\"",
            "[theme.ansi]\naccent = 3",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?} should be rejected");
        }
        let names = crate::theme::sets::names();
        let err = Config::parse("[theme]\nbase = \"neon\"").expect_err("unknown base");
        assert_eq!(
            err,
            format!("`theme.base`: unknown theme set `neon`: expected one of {names}")
        );
        assert!(
            names.contains("kanso-zen") && names.contains("mono"),
            "{names}"
        );
        let err = Config::parse("[theme.neon]\naccent = \"red\"").expect_err("unknown subtable");
        assert_eq!(
            err,
            format!("`[theme.neon]`: unknown theme set `neon`: expected one of {names}")
        );
    }

    #[test]
    fn view_kinds_cycle_both_ways() {
        assert_eq!(ViewKind::Layers.next(), ViewKind::Ego);
        assert_eq!(ViewKind::Diagram.next(), ViewKind::Layers);
        assert_eq!(ViewKind::Layers.prev(), ViewKind::Diagram);
        assert_eq!(ViewKind::Ego.prev(), ViewKind::Layers);
    }
}
