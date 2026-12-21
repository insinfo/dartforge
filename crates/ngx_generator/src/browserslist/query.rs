//! The browsers that queries as `last 2 versions` or `baseline widely available`
//! select (`index.js` and `parse.js` of browserslist 4.29.6).

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::config::{Config, MAX_EXACT_INTEGER, Usage};
use super::data::{BASELINE, BROWSERS, ES6_MODULE};

/// What is known about the versions of a browser.
struct Browser {
    name: &'static str,
    /// From old to new, with those to be released.
    versions: Vec<&'static str>,
    /// How many of them are released.
    released: usize,
    /// When each one was released, in days since 1970.
    dates: Vec<Option<i64>>,
    /// Percentages.
    usage: Vec<f64>,
}

impl Browser {
    fn released(&self) -> &[&'static str] {
        &self.versions[..self.released]
    }

    /// The version that has `version`, which may be in a range as `7.0-7.1`.
    fn resolved(&self, version: &str) -> Option<&'static str> {
        if let Some(v) = self.versions.iter().find(|v| **v == version) {
            return Some(v);
        }
        if self.name == "firefox" && version == "esr" {
            return Some(FIREFOX_ESR);
        }
        let in_range =
            |v: &&&'static str| v.contains('-') && v.split('-').any(|end| end == version);
        self.versions.iter().rfind(in_range).copied()
    }

    fn normalize(&self, version: &str) -> Option<&'static str> {
        self.resolved(version).or(match self.versions.as_slice() {
            [only] => Some(only),
            _ => None,
        })
    }
}

const FIREFOX_ESR: &str = "153";

static DATA: LazyLock<Vec<Browser>> = LazyLock::new(|| {
    BROWSERS
        .lines()
        .map(|line| {
            let mut fields = line.split('|');
            let mut field = || fields.next().unwrap_or("");
            let name = field();
            let versions: Vec<&str> = field().split(' ').collect();
            let unreleased: usize = field().parse().unwrap_or(0);
            let mut usage: Vec<f64> = field()
                .split(' ')
                .map(|u| u.parse().unwrap_or(0.0))
                .collect();
            usage.resize(versions.len(), 0.0);
            let mut day = 0;
            let dates = field().split(' ').map(|d| {
                let days: i64 = d.parse().ok()?;
                day += days;
                Some(day)
            });
            Browser {
                name,
                released: versions.len() - unreleased,
                dates: dates.collect(),
                versions,
                usage,
            }
        })
        .collect()
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    LastMajorVersions,
    LastVersions,
    OtherRuntime,
    LastBrowserMajorVersions,
    LastBrowserVersions,
    UnreleasedVersions,
    UnreleasedBrowserVersions,
    LastYears,
    Since,
    Baseline,
    Popularity,
    PopularityInMyStats,
    PopularityInConfigStats,
    PopularityInPlace,
    Cover,
    CoverIn,
    CoverConfig,
    Supports,
    BrowserRange,
    BrowserRay,
    FirefoxEsr,
    OperaMiniAll,
    Phantomjs19,
    Phantomjs21,
    BrowserVersion,
    BrowserslistConfig,
    ExtendsConfig,
    Defaults,
    Dead,
}

/// The kinds of queries, in the order in which they are tried. `\d` and `\w` are
/// ASCII, as in JavaScript.
static PATTERNS: LazyLock<Vec<(Kind, Regex)>> = LazyLock::new(|| {
    const NUMBER: &str = r"([0-9]+|[0-9]+\.[0-9]+|\.[0-9]+)";
    const WORD: &str = "([0-9A-Za-z_]+)";
    const PLACE: &str = "(?:alt-)?[0-9A-Za-z_][0-9A-Za-z_]";
    let list = [
        (Kind::LastMajorVersions, r"^last\s+([0-9]+)\s+major\s+versions?$".to_string()),
        (Kind::LastVersions, r"^last\s+([0-9]+)\s+versions?$".to_string()),
        (
            Kind::OtherRuntime,
            r"^(?:last\s+[0-9]+\s+|unreleased\s+|current\s+|maintained\s+)?(?:node|electron)(?:[^0-9A-Za-z_]|$)".to_string(),
        ),
        (Kind::LastBrowserMajorVersions, format!(r"^last\s+([0-9]+)\s+{WORD}\s+major\s+versions?$")),
        (Kind::LastBrowserVersions, format!(r"^last\s+([0-9]+)\s+{WORD}\s+versions?$")),
        (Kind::UnreleasedVersions, r"^unreleased\s+versions$".to_string()),
        (Kind::UnreleasedBrowserVersions, format!(r"^unreleased\s+{WORD}\s+versions?$")),
        (Kind::LastYears, r"^last\s+((?:[0-9]+\.)?[0-9]+)\s+years?$".to_string()),
        (Kind::Since, r"^since\s+([0-9]+)(?:-([0-9]+)(?:-([0-9]+))?)?$".to_string()),
        (
            Kind::Baseline,
            r"^baseline\s+(?:([0-9]+)|(newly|widely)\s+available(?:\s+on\s+([0-9]{4}-[0-9]{2}-[0-9]{2}))?)(\s+with\s+downstream)?(\s+including\s+kaios)?$".to_string(),
        ),
        (Kind::Popularity, format!(r"^(>=?|<=?)\s*{NUMBER}%$")),
        (Kind::PopularityInMyStats, format!(r"^(>=?|<=?)\s*{NUMBER}%\s+in\s+my\s+stats$")),
        (Kind::PopularityInConfigStats, format!(r"^(>=?|<=?)\s*{NUMBER}%\s+in\s+(\S+)\s+stats$")),
        (Kind::PopularityInPlace, format!(r"^(>=?|<=?)\s*{NUMBER}%\s+in\s+({PLACE})$")),
        (Kind::Cover, format!(r"^cover\s+{NUMBER}%$")),
        (Kind::CoverIn, format!(r"^cover\s+{NUMBER}%\s+in\s+(my\s+stats|{PLACE})$")),
        (Kind::CoverConfig, format!(r"^cover\s+{NUMBER}%\s+in\s+(\S+)\s+stats$")),
        (Kind::Supports, r"^(?:(fully|partially)\s+)?supports\s+([-0-9A-Za-z_]+)$".to_string()),
        (Kind::BrowserRange, format!(r"^{WORD}\s+([0-9.]+)\s*-\s*([0-9.]+)$")),
        (Kind::BrowserRay, format!(r"^{WORD}\s*(>=?|<=?)\s*([0-9.]+|esr)$")),
        (Kind::FirefoxEsr, r"^(?:firefox|ff|fx)\s+esr$".to_string()),
        (Kind::OperaMiniAll, r"(?:operamini|op_mini)\s+all".to_string()),
        (Kind::Phantomjs19, r"^phantomjs\s+1.9$".to_string()),
        (Kind::Phantomjs21, r"^phantomjs\s+2.1$".to_string()),
        (Kind::BrowserVersion, format!(r"^{WORD}\s+(tp|[0-9.]+)$")),
        (Kind::BrowserslistConfig, r"^browserslist\s+config$".to_string()),
        (Kind::ExtendsConfig, r"^extends\s+(\S.*)$".to_string()),
        (Kind::Defaults, "^defaults$".to_string()),
        (Kind::Dead, "^dead$".to_string()),
    ];
    let compiled = list
        .into_iter()
        .map(|(kind, pattern)| (kind, regex(&pattern)));
    compiled.collect()
});

static NOT: LazyLock<Regex> = LazyLock::new(|| regex(r"^not\s+"));
static COMPOSITION: LazyLock<Regex> = LazyLock::new(|| regex(r"\s+(and|or)\s+|,\s*"));
static UNFINISHED: LazyLock<Regex> = LazyLock::new(|| regex(r"\S\s*(?:,|\s(?:and|or))\s*$"));

fn regex(pattern: &str) -> Regex {
    Regex::new(&format!("(?i){pattern}")).expect("the pattern is valid")
}

/// A part of a list of queries: `not ie 11`.
struct Query {
    text: String,
    is_not: bool,
    /// Whether it restricts the queries before it, instead of adding to them.
    is_and: bool,
}

/// Separates `queries` at `and`, `or` and commas. A query that ends with one of them
/// goes on in the next one.
fn parse(queries: &[String]) -> Vec<Query> {
    fn block(text: &str, out: &mut Vec<Query>) {
        let mut add = |part: &str, is_and| {
            let text = part.trim().to_string();
            out.push(Query {
                is_not: NOT.is_match(&text),
                text,
                is_and,
            });
        };
        let mut start = 0;
        let mut is_and = false;
        for m in COMPOSITION.captures_iter(text) {
            let whole = m.get(0).map_or(0..0, |g| g.range());
            if whole.start != 0 {
                add(&text[start..whole.start], is_and);
            }
            is_and = m
                .get(1)
                .is_some_and(|w| w.as_str().eq_ignore_ascii_case("and"));
            start = whole.end;
        }
        add(&text[start..], is_and);
    }
    let mut out = Vec::new();
    let mut pending: Vec<&str> = Vec::new();
    for query in queries.iter().filter(|q| !q.is_empty()) {
        pending.push(query);
        if !UNFINISHED.is_match(query) {
            block(&pending.join("\n"), &mut out);
            pending.clear();
        }
    }
    if !pending.is_empty() {
        block(&pending.join("\n"), &mut out);
    }
    out
}

/// The whole number at the start.
fn integer(text: &str) -> Option<u64> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

/// The number at the start; NaN when there is none.
fn float(text: &str) -> f64 {
    let mut has_point = false;
    let end = text.find(|c: char| {
        let is_point = c == '.' && !has_point;
        has_point |= is_point;
        !is_point && !c.is_ascii_digit()
    });
    let number = &text[..end.unwrap_or(text.len())];
    number.trim_end_matches('.').parse().unwrap_or(f64::NAN)
}

/// The end of a range of versions, as `15.6-15.8`.
fn last_float(version: &str) -> f64 {
    match version.split_once('-') {
        Some((_, last)) if !last.is_empty() => float(last),
        _ => float(version),
    }
}

/// The days since 1970 of a date, whose month and day may be out of range.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = year + (month - 1).div_euclid(12);
    let month = (month - 1).rem_euclid(12) + 1;
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year + day - 1 - 719_468
}

/// The year, the month and the day.
fn date(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z - era * 146_097;
    let of_century = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * of_century + of_century / 4 - of_century / 100);
    let m = (5 * of_year + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = of_century + era * 400 + i64::from(month <= 2);
    (year, month, of_year - (153 * m + 2) / 5 + 1)
}

/// Finds the browsers that queries select.
pub(super) struct Browserslist<'a> {
    pub config: &'a Config<'a>,
    /// What `defaults` means.
    pub defaults: &'a [String],
    /// Seconds since 1970.
    pub now: i64,
}

type Found = Result<Vec<String>, String>;

impl Browserslist<'_> {
    /// The browsers as `<name> <version>`, sorted by name and from new to old.
    pub fn resolve(&self, queries: &[String]) -> Found {
        self.sorted(queries, false)
    }

    fn sorted(&self, queries: &[String], in_config: bool) -> Found {
        fn numbers(version: &str) -> [u64; 3] {
            // Safari TP comes after the others.
            if version == "TP" {
                return [1 << 30, 0, 0];
            }
            let mut parts = version.split('.');
            [0; 3].map(|_| parts.next().and_then(integer).unwrap_or(0))
        }
        let mut seen = HashSet::new();
        let mut found = self.select_all(queries, in_config)?;
        found.retain(|b| seen.insert(b.clone()));
        found.sort_by_cached_key(|browser| {
            let (name, version) = browser.split_once(' ').unwrap_or((browser, ""));
            let version = version.split('-').next().unwrap_or("");
            (name.to_string(), std::cmp::Reverse(numbers(version)))
        });
        Ok(found)
    }

    fn select_all(&self, queries: &[String], in_config: bool) -> Found {
        let mut result: Vec<String> = Vec::new();
        for (i, query) in parse(queries).iter().enumerate() {
            if query.is_not && i == 0 {
                return Err(format!(
                    "Write any browsers query (for instance, `defaults`) before `{}`",
                    query.text
                ));
            }
            let mut selected = self.select(query, in_config)?;
            for browser in &mut selected {
                if let Some(name) = browser.strip_suffix(" 0") {
                    *browser = format!("{name} {}", named(name)?.versions[0]);
                }
            }
            if query.is_not || query.is_and {
                let filter: HashSet<String> = selected.into_iter().collect();
                result.retain(|b| filter.contains(b) != query.is_not);
            } else {
                result.append(&mut selected);
            }
        }
        Ok(result)
    }

    fn select(&self, query: &Query, in_config: bool) -> Found {
        let text = &query.text;
        let start = NOT.find(text).map_or(0, |m| m.end());
        let rest = &text[start..];
        // `(?i)` also matches two characters that JavaScript does not take for a K
        // and an S.
        let ascii = rest.replace(['\u{212a}', '\u{17f}'], "\u{fffd}");
        let mut patterns = PATTERNS.iter();
        let found = patterns.find_map(|(kind, r)| Some((*kind, r.captures(&ascii)?)));
        let Some((kind, args)) = found else {
            return Err(if browser(text).is_some() {
                format!("Specify versions in Browserslist query for browser {text}")
            } else {
                format!(
                    "Unknown browser query `{text}`. Maybe you are using old Browserslist or made typo in \
                     query."
                )
            });
        };
        let arg = |i: usize| args.get(i).map_or("", |m| m.as_str());
        // A number of versions that does not fit is more than there are.
        let count = || arg(1).parse().unwrap_or(usize::MAX);
        let of = |b: &Browser, versions: &[&str]| -> Vec<String> {
            versions.iter().map(|v| format!("{} {v}", b.name)).collect()
        };
        let filtered = |b: &Browser, keep: &dyn Fn(&str) -> bool| {
            let versions: Vec<&str> = b.released().iter().copied().filter(|v| keep(v)).collect();
            of(b, &versions)
        };
        let unreleased = |b: &Browser| of(b, &b.versions[b.released..]);
        Ok(match kind {
            Kind::LastMajorVersions => DATA
                .iter()
                .flat_map(|b| jump(b, last_major(b.released(), count()), count()))
                .collect(),
            Kind::LastVersions => DATA
                .iter()
                .flat_map(|b| jump(b, last(b.released(), count()), count()))
                .collect(),
            Kind::LastBrowserMajorVersions => {
                let b = named(arg(2))?;
                jump(b, last_major(b.released(), count()), count())
            }
            Kind::LastBrowserVersions => {
                let b = named(arg(2))?;
                jump(b, last(b.released(), count()), count())
            }
            Kind::UnreleasedVersions => DATA.iter().flat_map(unreleased).collect(),
            Kind::UnreleasedBrowserVersions => unreleased(named(arg(1))?),
            Kind::LastYears => {
                let year = 365.259641 * 24.0 * 60.0 * 60.0;
                let years: f64 = arg(1).parse().unwrap_or(f64::INFINITY);
                since(self.now as f64 - year * years)
            }
            Kind::Since => {
                let at = |i: usize| match arg(i) {
                    "" => 1,
                    n => n.parse().unwrap_or(i64::from(i32::MAX)),
                };
                since(days(at(1), at(2), at(3)) as f64 * 86_400.0)
            }
            Kind::Baseline => self.baseline(&args, in_config)?,
            Kind::Popularity => by_usage(&global_usage(), arg(1), arg(2)),
            Kind::PopularityInMyStats => {
                let stats = self.my_stats()?.into_iter();
                let stats: Vec<_> = stats.filter_map(|(b, u)| Some((b, u.value?))).collect();
                by_usage(&stats, arg(1), arg(2))
            }
            Kind::PopularityInPlace => return Err(unknown_place(arg(3))),
            Kind::Cover => {
                let usage = global_usage().into_iter();
                cover(usage.map(|(b, u)| (b, u, false)).collect(), arg(1))?
            }
            Kind::CoverIn if arg(2).len() > 6 => {
                let stats = self.my_stats()?.into_iter();
                let stats = stats.map(|(b, u)| (b, u.value.unwrap_or(0.0), u.integer));
                cover(stats.collect(), arg(1))?
            }
            Kind::CoverIn => return Err(unknown_place(arg(2))),
            Kind::Supports => supports(text, arg(1), arg(2))?,
            Kind::BrowserRange => {
                let b = named(arg(1))?;
                let bound = |i: usize| float(b.normalize(arg(i)).unwrap_or(arg(i)));
                let (from, to) = (bound(2), bound(3));
                filtered(b, &|v| last_float(v) >= from && float(v) <= to)
            }
            Kind::BrowserRay => {
                let b = named(arg(1))?;
                let mut version = arg(3);
                if version.eq_ignore_ascii_case("esr") {
                    version = b
                        .resolved("esr")
                        .ok_or_else(|| format!("Unknown version {version} of {}", arg(1)))?;
                }
                let (bound, end) = (float(version), last_float(version));
                match arg(2) {
                    ">" => filtered(b, &|v| last_float(v) > end),
                    ">=" => filtered(b, &|v| last_float(v) >= end),
                    "<" => filtered(b, &|v| float(v) < bound),
                    _ => filtered(b, &|v| float(v) <= bound),
                }
            }
            Kind::FirefoxEsr => vec![format!("firefox {FIREFOX_ESR}")],
            Kind::OperaMiniAll => vec!["op_mini all".to_string()],
            Kind::Phantomjs19 => vec!["safari 5".to_string()],
            Kind::Phantomjs21 => vec!["safari 6".to_string()],
            Kind::BrowserVersion => {
                let b = named(arg(1))?;
                let version = arg(2);
                let version = if version.eq_ignore_ascii_case("tp") {
                    "TP"
                } else {
                    version
                };
                let other = if version.contains('.') {
                    version.strip_suffix(".0").unwrap_or(version).to_string()
                } else {
                    format!("{version}.0")
                };
                let known = b.normalize(version).or_else(|| b.normalize(&other));
                let known =
                    known.ok_or_else(|| format!("Unknown version {version} of {}", arg(1)))?;
                vec![format!("{} {known}", b.name)]
            }
            Kind::BrowserslistConfig => {
                if in_config {
                    return Err(format!("`{text}` is in the configuration itself."));
                }
                let queries = self.config.load()?;
                let queries = queries.as_deref().unwrap_or(self.defaults);
                return self.sorted(queries, true);
            }
            Kind::Defaults => return self.select_all(self.defaults, in_config),
            Kind::Dead => {
                let dead = [
                    "Baidu >= 0",
                    "ie <= 11",
                    "ie_mob <= 11",
                    "bb <= 10",
                    "op_mob <= 12.1",
                    "samsung 4",
                ];
                return self.select_all(&dead.map(str::to_string), in_config);
            }
            Kind::OtherRuntime => {
                return Err(format!(
                    "`{text}` is not supported: ngx has no data of Node.js and Electron."
                ));
            }
            Kind::ExtendsConfig | Kind::PopularityInConfigStats | Kind::CoverConfig => {
                return Err(format!(
                    "`{text}` is not supported: ngx does not run the JavaScript of shared configurations. \
                     Write their queries in the configuration of the project."
                ));
            }
        })
    }

    fn my_stats(&self) -> Result<Vec<(String, Usage)>, String> {
        let versions = |name: &str| {
            let known = DATA.iter().find(|b| b.name == name)?;
            Some(known.versions.as_slice())
        };
        let stats = self.config.stats(versions)?;
        stats.ok_or_else(|| "Custom usage statistics was not provided".to_string())
    }

    /// The first versions that have the features of Baseline, at some date.
    fn baseline(&self, args: &Captures, in_config: bool) -> Found {
        let arg = |i: usize| args.get(i).map(|m| m.as_str());
        let today = self.now.div_euclid(86_400);
        let at = if let Some(year) = arg(1) {
            let year = year.parse().unwrap_or(i64::from(i32::MAX));
            days(year, 12, 31)
        } else if arg(2).is_some_and(|a| a.eq_ignore_ascii_case("newly")) {
            if arg(3).is_some() {
                return Err(
                    "Using newly available with a date is not supported, please use \"widely available on \
                     YYYY-MM-DD\" and add 30 months to the date you specified."
                        .to_string(),
                );
            }
            today
        } else {
            // 30 months after all the browsers had them.
            let from = arg(3).map_or(today, |d| {
                let n = |r: std::ops::Range<usize>| d[r].parse().unwrap_or(0);
                days(n(0..4), n(5..7), n(8..10))
            });
            let (year, month, day) = date(from);
            days(year, month - 30, day)
        };
        let (year, month, day) = date(at);
        if year < 2002 {
            return Err(
                "None of the browsers in the core set were released before 2002.  Please use a date after \
                 2002."
                    .to_string(),
            );
        }
        if year > date(today).0 {
            return Err(
                "There are no browser versions compatible with Baseline in the future".to_string(),
            );
        }
        const CORE: [&str; 7] = [
            "chrome", "and_chr", "edge", "firefox", "and_ff", "safari", "ios_saf",
        ];
        let day = format!("{year:04}-{month:02}-{day:02}");
        let mut queries = Vec::new();
        for line in BASELINE.lines() {
            let mut changes = line.split('|');
            let name = changes.next().unwrap_or("");
            let is_asked =
                CORE.contains(&name) || arg(if name == "kaios" { 5 } else { 4 }).is_some();
            if !is_asked {
                continue;
            }
            // All of them, before Baseline.
            let mut version = (day.as_str() < "2015-07-29").then_some("0");
            for change in changes {
                let (from, first) = change.split_once(' ').unwrap_or((change, ""));
                if from > day.as_str() {
                    break;
                }
                version = Some(first);
            }
            queries.extend(version.map(|v| format!("{name} >= {v}")));
        }
        self.select_all(&queries, in_config)
    }
}

fn browser(name: &str) -> Option<&'static Browser> {
    let name = name.to_lowercase();
    let name = match name.as_str() {
        "fx" | "ff" => "firefox",
        "ios" => "ios_saf",
        "explorer" => "ie",
        "blackberry" => "bb",
        "explorermobile" => "ie_mob",
        "operamini" => "op_mini",
        "operamobile" => "op_mob",
        "chromeandroid" => "and_chr",
        "firefoxandroid" => "and_ff",
        "ucandroid" => "and_uc",
        "qqandroid" => "and_qq",
        name => name,
    };
    DATA.iter().find(|b| b.name == name)
}

fn named(name: &str) -> Result<&'static Browser, String> {
    browser(name).ok_or_else(|| format!("Unknown browser {name}"))
}

fn unknown_place(place: &str) -> String {
    format!(
        "The usage in `{place}` is not supported: ngx only has the global one. Use \
         `browserslist-stats.json` and `in my stats`."
    )
}

/// The last `count` items, and all of them for 0.
fn last<'v>(list: &'v [&'static str], count: usize) -> &'v [&'static str] {
    if count == 0 || count >= list.len() {
        list
    } else {
        &list[list.len() - count..]
    }
}

fn last_major<'v>(released: &'v [&'static str], count: usize) -> &'v [&'static str] {
    let mut majors: Vec<Option<u64>> = Vec::new();
    for major in released.iter().map(|v| integer(v)) {
        if !majors.contains(&major) {
            majors.push(major);
        }
    }
    let at = majors.len().checked_sub(count).and_then(|i| majors.get(i));
    let minimum = at.copied().flatten().unwrap_or(0);
    if minimum == 0 {
        return released;
    }
    let is_after = |v: &&'static str| integer(v).unwrap_or(minimum) >= minimum;
    let kept = released.iter().rev().take_while(|v| is_after(v)).count();
    &released[released.len() - kept..]
}

/// Some mobile browsers go from an old version to the last one.
fn jump(b: &Browser, versions: &[&'static str], count: usize) -> Vec<String> {
    let jump = match b.name {
        "android" => named("chrome").ok().and_then(|chrome| {
            let released = chrome.released();
            let at = released.iter().position(|v| *v == "37")?;
            Some(released.len() - at)
        }),
        "op_mob" => {
            let newest = b.released().last().and_then(|v| integer(v));
            newest.map(|v| v as usize - 14 + 1)
        }
        _ => None,
    };
    let versions = match jump {
        Some(jump) if count <= jump => last(versions, 1),
        Some(jump) => last(versions, count.saturating_add(1) - jump),
        None => versions,
    };
    versions.iter().map(|v| format!("{} {v}", b.name)).collect()
}

fn since(seconds: f64) -> Vec<String> {
    let released = DATA.iter().flat_map(|b| {
        let dates = b.versions.iter().zip(&b.dates);
        dates.filter_map(move |(v, day)| {
            let is_after = (*day)? as f64 * 86_400.0 >= seconds;
            is_after.then(|| format!("{} {v}", b.name))
        })
    });
    released.collect()
}

/// The usage of each browser, in the order of the properties of an object in
/// JavaScript: whole numbers first.
fn global_usage() -> Vec<(String, f64)> {
    let is_integer =
        |v: &str| v == "0" || !v.starts_with('0') && v.bytes().all(|b| b.is_ascii_digit());
    let mut out = Vec::new();
    for b in DATA.iter() {
        for integers in [true, false] {
            for (v, usage) in b.versions.iter().zip(&b.usage) {
                if is_integer(v) == integers {
                    out.push((format!("{} {v}", b.name), *usage));
                }
            }
        }
    }
    out
}

fn by_usage(usage: &[(String, f64)], sign: &str, popularity: &str) -> Vec<String> {
    let bound: f64 = popularity.parse().unwrap_or(f64::NAN);
    let is_selected = |usage: f64| match sign {
        "<" => usage < bound,
        "<=" => usage <= bound,
        ">" => usage > bound,
        _ => usage >= bound,
    };
    let selected = usage.iter().filter(|(_, u)| is_selected(*u));
    selected.map(|(b, _)| b.clone()).collect()
}

/// The most used versions that `percentage` of the users have. `usage` has the
/// name, the usage and whether it is an `int` of Dart; between equal usages its
/// order decides.
fn cover(mut usage: Vec<(String, f64, bool)>, percentage: &str) -> Found {
    let coverage: f64 = percentage.parse().unwrap_or(f64::NAN);
    // Stable, and `==` before the order: -0.0 and 0.0 are equal.
    usage.sort_by(|a, b| {
        if a.1 == b.1 {
            std::cmp::Ordering::Equal
        } else {
            b.1.total_cmp(&a.1)
        }
    });
    // `num covered = 0` of Dart: an `int` until a `double` is added.
    let mut covered = 0.0;
    let mut integer = true;
    let mut out = Vec::new();
    for (browser, usage, is_integer) in usage {
        if usage == 0.0 {
            break;
        }
        covered += usage;
        integer &= is_integer;
        // Past 2^53 the double may already be rounded; the `int` is not.
        if integer && covered.abs() >= MAX_EXACT_INTEGER {
            return Err(
                "Usage statistics whose integers add up to 2^53 or more are not supported by this generator."
                    .to_string(),
            );
        }
        out.push(browser);
        if covered >= coverage {
            break;
        }
    }
    Ok(out)
}

fn supports(query: &str, how: &str, feature: &str) -> Found {
    if feature != "es6-module" {
        return Err(format!(
            "`{query}` is not supported: ngx only has the data of `es6-module`."
        ));
    }
    let partially = !how.eq_ignore_ascii_case("fully");
    let mut out = Vec::new();
    for line in ES6_MODULE.lines() {
        let (name, versions) = line.split_once('|').unwrap_or((line, ""));
        let has = |v: &str| {
            let mut versions = versions.split(' ');
            versions.any(|s| s == v || partially && s.strip_prefix('~') == Some(v))
        };
        let versions = named(name)?.versions.iter().filter(|v| has(v));
        out.extend(versions.map(|v| format!("{name} {v}")));
    }
    Ok(out)
}
