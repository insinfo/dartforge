//! What the browsers of a project do not have (`internal/compat`). The tables are
//! made from those of the official compiler.

use rustc_hash::FxHashMap;

use super::decl_table::D;

/// A browser engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Engine {
    Chrome,
    Edge,
    Firefox,
    Ie,
    Ios,
    Opera,
    Safari,
}

impl Engine {
    fn name(self) -> &'static str {
        match self {
            Engine::Chrome => "chrome",
            Engine::Edge => "edge",
            Engine::Firefox => "firefox",
            Engine::Ie => "ie",
            Engine::Ios => "ios",
            Engine::Opera => "opera",
            Engine::Safari => "safari",
        }
    }
}

/// The features that are converted, as bits.
pub(crate) mod feature {
    pub const COLOR_FUNCTIONS: u32 = 1 << 0;
    pub const GRADIENT_DOUBLE_POSITION: u32 = 1 << 1;
    pub const GRADIENT_INTERPOLATION: u32 = 1 << 2;
    pub const GRADIENT_MIDPOINTS: u32 = 1 << 3;
    pub const HWB: u32 = 1 << 4;
    pub const HEX_RGBA: u32 = 1 << 5;
    pub const INSET_PROPERTY: u32 = 1 << 6;
    pub const IS_PSEUDO_CLASS: u32 = 1 << 7;
    pub const MEDIA_RANGE: u32 = 1 << 8;
    pub const MODERN_RGB_HSL: u32 = 1 << 9;
    pub const NESTING: u32 = 1 << 10;
    pub const REBECCA_PURPLE: u32 = 1 << 11;
}

/// The vendor prefixes, as bits.
pub(crate) mod prefix {
    pub const KHTML: u32 = 1 << 0;
    pub const MOZ: u32 = 1 << 1;
    pub const MS: u32 = 1 << 2;
    pub const O: u32 = 1 << 3;
    pub const WEBKIT: u32 = 1 << 4;
}

pub(crate) type Version = (u16, u16, u16);

/// The oldest version of each engine that a style sheet is for.
#[derive(Clone, Debug)]
pub(crate) struct Targets {
    /// In the order of [`Engine`].
    versions: Vec<(Engine, Version)>,
    /// The features that one of them does not have.
    unsupported: u32,
    /// The prefixes that each property needs.
    prefixes: FxHashMap<D, u32>,
}

impl Targets {
    pub fn new(mut versions: Vec<(Engine, Version)>) -> Self {
        versions.sort_unstable();
        let version_of = |engine| versions.iter().find(|(e, _)| *e == engine).map(|v| v.1);
        let lacks = |starts: &[(Engine, Version)]| {
            versions.iter().any(|(engine, version)| {
                let start = starts.iter().find(|(e, _)| e == engine);
                start.is_none_or(|(_, start)| start > version)
            })
        };
        let unsupported = FEATURES
            .iter()
            .filter(|(_, starts)| lacks(starts))
            .fold(0, |all, (feature, _)| all | feature);
        let needs = |(engine, prefix, until): &(Engine, u32, Option<Version>)| {
            let version = version_of(*engine)?;
            until.is_none_or(|until| until > version).then_some(*prefix)
        };
        let prefixes = PREFIXES.iter().filter_map(|(property, rows)| {
            let all = rows.iter().filter_map(needs).fold(0, |all, p| all | p);
            (all != 0).then_some((*property, all))
        });
        Targets {
            unsupported,
            prefixes: prefixes.collect(),
            versions,
        }
    }

    /// Browsers without what `lowers` names.
    #[cfg(test)]
    pub fn for_test(lowers: &str) -> Self {
        let prefixes = PREFIXES.iter().map(|(property, rows)| {
            let all = rows.iter().fold(0, |all, (_, prefix, _)| all | prefix);
            (*property, all)
        });
        Targets {
            versions: Vec::new(),
            unsupported: match lowers {
                "all" | "everything" => u32::MAX,
                "nesting" => feature::NESTING,
                _ => 0,
            },
            prefixes: prefixes.filter(|_| lowers == "prefixes").collect(),
        }
    }

    /// The browsers that Angular 22 supports.
    pub fn angular() -> Self {
        Self::new(vec![
            (Engine::Chrome, (119, 0, 0)),
            (Engine::Edge, (119, 0, 0)),
            (Engine::Firefox, (119, 0, 0)),
            (Engine::Ios, (17, 0, 0)),
            (Engine::Safari, (17, 0, 0)),
        ])
    }

    /// Whether one of the browsers does not have one of `features`.
    pub fn lowers(&self, features: u32) -> bool {
        self.unsupported & features != 0
    }

    pub fn prefixes(&self, property: D) -> u32 {
        self.prefixes.get(property).copied().unwrap_or(0)
    }

    /// The properties that need a prefix.
    pub fn prefixed(&self) -> impl Iterator<Item = D> {
        self.prefixes.keys().copied()
    }
}

impl std::fmt::Display for Targets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, (engine, (major, minor, patch))) in self.versions.iter().enumerate() {
            let separator = if i > 0 { ", " } else { "" };
            write!(f, "{separator}{}{major}", engine.name())?;
            if *minor != 0 || *patch != 0 {
                write!(f, ".{minor}")?;
            }
            if *patch != 0 {
                write!(f, ".{patch}")?;
            }
        }
        Ok(())
    }
}

/// The first version of each engine with each feature. An engine that is not
/// there never had it.
const FEATURES: [(u32, &[(Engine, Version)]); 12] = [
    (
        feature::COLOR_FUNCTIONS,
        &[
            (Engine::Chrome, (111, 0, 0)),
            (Engine::Edge, (111, 0, 0)),
            (Engine::Firefox, (113, 0, 0)),
            (Engine::Ios, (15, 4, 0)),
            (Engine::Opera, (97, 0, 0)),
            (Engine::Safari, (15, 4, 0)),
        ],
    ),
    (
        feature::GRADIENT_DOUBLE_POSITION,
        &[
            (Engine::Chrome, (72, 0, 0)),
            (Engine::Edge, (79, 0, 0)),
            (Engine::Firefox, (83, 0, 0)),
            (Engine::Ios, (12, 2, 0)),
            (Engine::Opera, (60, 0, 0)),
            (Engine::Safari, (12, 1, 0)),
        ],
    ),
    (
        feature::GRADIENT_INTERPOLATION,
        &[
            (Engine::Chrome, (111, 0, 0)),
            (Engine::Edge, (111, 0, 0)),
            (Engine::Firefox, (137, 0, 0)),
            (Engine::Ios, (16, 2, 0)),
            (Engine::Opera, (97, 0, 0)),
            (Engine::Safari, (16, 2, 0)),
        ],
    ),
    (
        feature::GRADIENT_MIDPOINTS,
        &[
            (Engine::Chrome, (40, 0, 0)),
            (Engine::Edge, (79, 0, 0)),
            (Engine::Firefox, (36, 0, 0)),
            (Engine::Ios, (7, 0, 0)),
            (Engine::Opera, (27, 0, 0)),
            (Engine::Safari, (7, 0, 0)),
        ],
    ),
    (
        feature::HWB,
        &[
            (Engine::Chrome, (101, 0, 0)),
            (Engine::Edge, (101, 0, 0)),
            (Engine::Firefox, (96, 0, 0)),
            (Engine::Ios, (15, 0, 0)),
            (Engine::Opera, (87, 0, 0)),
            (Engine::Safari, (15, 0, 0)),
        ],
    ),
    (
        feature::HEX_RGBA,
        &[
            (Engine::Chrome, (62, 0, 0)),
            (Engine::Edge, (79, 0, 0)),
            (Engine::Firefox, (49, 0, 0)),
            (Engine::Ios, (9, 3, 0)),
            (Engine::Opera, (49, 0, 0)),
            (Engine::Safari, (10, 0, 0)),
        ],
    ),
    (
        feature::INSET_PROPERTY,
        &[
            (Engine::Chrome, (87, 0, 0)),
            (Engine::Edge, (87, 0, 0)),
            (Engine::Firefox, (66, 0, 0)),
            (Engine::Ios, (14, 5, 0)),
            (Engine::Opera, (73, 0, 0)),
            (Engine::Safari, (14, 1, 0)),
        ],
    ),
    (
        feature::IS_PSEUDO_CLASS,
        &[
            (Engine::Chrome, (88, 0, 0)),
            (Engine::Edge, (88, 0, 0)),
            (Engine::Firefox, (78, 0, 0)),
            (Engine::Ios, (14, 0, 0)),
            (Engine::Opera, (75, 0, 0)),
            (Engine::Safari, (14, 0, 0)),
        ],
    ),
    (
        feature::MEDIA_RANGE,
        &[
            (Engine::Chrome, (104, 0, 0)),
            (Engine::Edge, (104, 0, 0)),
            (Engine::Firefox, (63, 0, 0)),
            (Engine::Ios, (16, 4, 0)),
            (Engine::Opera, (91, 0, 0)),
            (Engine::Safari, (16, 4, 0)),
        ],
    ),
    (
        feature::MODERN_RGB_HSL,
        &[
            (Engine::Chrome, (66, 0, 0)),
            (Engine::Edge, (79, 0, 0)),
            (Engine::Firefox, (52, 0, 0)),
            (Engine::Ios, (12, 2, 0)),
            (Engine::Opera, (53, 0, 0)),
            (Engine::Safari, (12, 1, 0)),
        ],
    ),
    (
        feature::NESTING,
        &[
            (Engine::Chrome, (120, 0, 0)),
            (Engine::Edge, (120, 0, 0)),
            (Engine::Firefox, (117, 0, 0)),
            (Engine::Ios, (17, 2, 0)),
            (Engine::Opera, (106, 0, 0)),
            (Engine::Safari, (17, 2, 0)),
        ],
    ),
    (
        feature::REBECCA_PURPLE,
        &[
            (Engine::Chrome, (38, 0, 0)),
            (Engine::Edge, (12, 0, 0)),
            (Engine::Firefox, (33, 0, 0)),
            (Engine::Ie, (11, 0, 0)),
            (Engine::Ios, (8, 0, 0)),
            (Engine::Opera, (25, 0, 0)),
            (Engine::Safari, (9, 0, 0)),
        ],
    ),
];

/// The prefix that a property needs in the versions of an engine before one;
/// `None` for every version.
type PrefixRow = (Engine, u32, Option<Version>);

const PREFIXES: [(D, &[PrefixRow]); 33] = [
    (
        "appearance",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((84, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((84, 0, 0))),
            (Engine::Firefox, prefix::MOZ, Some((80, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((73, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "backdrop-filter",
        &[
            (Engine::Ios, prefix::WEBKIT, Some((18, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((18, 0, 0))),
        ],
    ),
    (
        "background-clip",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::MS, Some((15, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((5, 0, 0))),
        ],
    ),
    (
        "box-decoration-break",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((130, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((130, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((116, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "clip-path",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((55, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((13, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((42, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((13, 1, 0))),
        ],
    ),
    (
        "font-kerning",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((33, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((12, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((20, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((9, 1, 0))),
        ],
    ),
    (
        "height",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Firefox, prefix::WEBKIT, None),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "hyphens",
        &[
            (Engine::Edge, prefix::MS, Some((79, 0, 0))),
            (Engine::Firefox, prefix::MOZ, Some((43, 0, 0))),
            (Engine::Ie, prefix::MS, None),
            (Engine::Ios, prefix::WEBKIT, Some((17, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((17, 0, 0))),
        ],
    ),
    (
        "initial-letter",
        &[
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "mask",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-composite",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-image",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, None),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-origin",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-position",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-repeat",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "mask-size",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((120, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((15, 4, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((106, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "max-height",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "max-width",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "min-height",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "min-width",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "position",
        &[
            (Engine::Ios, prefix::WEBKIT, Some((13, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((13, 0, 0))),
        ],
    ),
    (
        "print-color-adjust",
        &[
            (Engine::Chrome, prefix::WEBKIT, None),
            (Engine::Edge, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, None),
            (Engine::Safari, prefix::WEBKIT, Some((15, 4, 0))),
        ],
    ),
    (
        "tab-size",
        &[
            (Engine::Firefox, prefix::MOZ, Some((91, 0, 0))),
            (Engine::Opera, prefix::O, Some((15, 0, 0))),
        ],
    ),
    (
        "text-decoration-color",
        &[
            (Engine::Firefox, prefix::MOZ, Some((36, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((12, 2, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((12, 1, 0))),
        ],
    ),
    (
        "text-decoration-line",
        &[
            (Engine::Firefox, prefix::MOZ, Some((36, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, Some((12, 2, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((12, 1, 0))),
        ],
    ),
    (
        "text-decoration-skip",
        &[
            (Engine::Ios, prefix::WEBKIT, Some((12, 2, 0))),
            (Engine::Safari, prefix::WEBKIT, Some((12, 1, 0))),
        ],
    ),
    (
        "text-emphasis-color",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((85, 0, 0))),
        ],
    ),
    (
        "text-emphasis-position",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((85, 0, 0))),
        ],
    ),
    (
        "text-emphasis-style",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((99, 0, 0))),
            (Engine::Opera, prefix::WEBKIT, Some((85, 0, 0))),
        ],
    ),
    (
        "text-orientation",
        &[(Engine::Safari, prefix::WEBKIT, Some((14, 0, 0)))],
    ),
    (
        "text-size-adjust",
        &[
            (Engine::Edge, prefix::MS, Some((79, 0, 0))),
            (Engine::Ios, prefix::WEBKIT, None),
        ],
    ),
    (
        "user-select",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((54, 0, 0))),
            (Engine::Edge, prefix::MS, Some((79, 0, 0))),
            (Engine::Firefox, prefix::MOZ, Some((69, 0, 0))),
            (Engine::Ie, prefix::MS, None),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((41, 0, 0))),
            (Engine::Safari, prefix::KHTML, Some((3, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
    (
        "width",
        &[
            (Engine::Chrome, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Edge, prefix::WEBKIT, Some((138, 0, 0))),
            (Engine::Firefox, prefix::WEBKIT, None),
            (Engine::Ios, prefix::WEBKIT, None),
            (Engine::Opera, prefix::WEBKIT, Some((122, 0, 0))),
            (Engine::Safari, prefix::WEBKIT, None),
        ],
    ),
];
