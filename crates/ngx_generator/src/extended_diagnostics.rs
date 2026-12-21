//! The options of `ngx.json` that check templates, and the warnings they turn on.

use serde_json::Value;

/// A check of the official compiler for templates that compile but likely do not
/// do what their author meant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Check {
    ControlFlowPreventingContentProjection,
    DeferTriggerMisconfiguration,
    InvalidBananaInBox,
    NullishCoalescingNotNullable,
    MissingControlFlowDirective,
    TextAttributeNotBinding,
    MissingNgForOfLet,
    SuffixNotSupported,
    OptionalChainNotNullable,
    SkipHydrationNotStatic,
    InterpolatedSignalNotInvoked,
    UninvokedFunctionInEventBinding,
    UnusedLetDeclaration,
    UnusedStandaloneImports,
    UnparenthesizedNullishCoalescing,
    UninvokedTrackFunction,
    MissingStructuralDirective,
    UninvokedFunctionInTextInterpolation,
    NumericCssPropertyRequiresUnit,
}

/// Every check, its name in `ngx.json` and its code. The official compiler
/// accepts the names of the two checks of nullable types, which need types that
/// it does not have, and never reports them.
const CHECKS: [(Check, &str, &str); 19] = [
    (
        Check::ControlFlowPreventingContentProjection,
        "controlFlowPreventingContentProjection",
        "NG8011",
    ),
    (
        Check::DeferTriggerMisconfiguration,
        "deferTriggerMisconfiguration",
        "NG8021",
    ),
    (Check::InvalidBananaInBox, "invalidBananaInBox", "NG8101"),
    (
        Check::NullishCoalescingNotNullable,
        "nullishCoalescingNotNullable",
        "NG8102",
    ),
    (
        Check::MissingControlFlowDirective,
        "missingControlFlowDirective",
        "NG8103",
    ),
    (
        Check::TextAttributeNotBinding,
        "textAttributeNotBinding",
        "NG8104",
    ),
    (Check::MissingNgForOfLet, "missingNgForOfLet", "NG8105"),
    (Check::SuffixNotSupported, "suffixNotSupported", "NG8106"),
    (
        Check::OptionalChainNotNullable,
        "optionalChainNotNullable",
        "NG8107",
    ),
    (
        Check::SkipHydrationNotStatic,
        "skipHydrationNotStatic",
        "NG8108",
    ),
    (
        Check::InterpolatedSignalNotInvoked,
        "interpolatedSignalNotInvoked",
        "NG8109",
    ),
    (
        Check::UninvokedFunctionInEventBinding,
        "uninvokedFunctionInEventBinding",
        "NG8111",
    ),
    (
        Check::UnusedLetDeclaration,
        "unusedLetDeclaration",
        "NG8112",
    ),
    (
        Check::UnusedStandaloneImports,
        "unusedStandaloneImports",
        "NG8113",
    ),
    (
        Check::UnparenthesizedNullishCoalescing,
        "unparenthesizedNullishCoalescing",
        "NG8114",
    ),
    (
        Check::UninvokedTrackFunction,
        "uninvokedTrackFunction",
        "NG8115",
    ),
    (
        Check::MissingStructuralDirective,
        "missingStructuralDirective",
        "NG8116",
    ),
    (
        Check::UninvokedFunctionInTextInterpolation,
        "uninvokedFunctionInTextInterpolation",
        "NG8117",
    ),
    (
        Check::NumericCssPropertyRequiresUnit,
        "numericCssPropertyRequiresUnit",
        "NG8119",
    ),
];

impl Check {
    /// The code of the diagnostic, as in `NG8113`.
    pub fn code(self) -> &'static str {
        CHECKS[self as usize].2
    }
}

/// What a check does when it finds something.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Category {
    #[default]
    Warning,
    Error,
    Suppress,
}

/// The options that `ngx.json` shares with the checks.
#[derive(Clone, Debug, Default)]
pub struct CheckOptions {
    default_category: Category,
    /// By the place of the check in [`CHECKS`].
    categories: [Option<Category>; CHECKS.len()],
    /// Whether an event that looks like a misspelled output is an error.
    pub strict_unclaimed_event_names: bool,
    /// Whether the elements get an attribute with the place of their tag.
    pub enable_template_source_locations: bool,
    /// Whether the line endings of the ICU messages of template files are
    /// normalized.
    pub normalize_icus: bool,
    /// `defaultChangeDetection` is `eager`: a component without
    /// `changeDetection` is not OnPush.
    pub eager_by_default: bool,
}

impl CheckOptions {
    /// What `check` does when it finds something.
    pub fn category(&self, check: Check) -> Category {
        self.categories[check as usize].unwrap_or(self.default_category)
    }

    /// Whether `check` runs.
    pub fn is_on(&self, check: Check) -> bool {
        self.category(check) != Category::Suppress
    }

    /// Whether any check runs.
    pub fn is_any_on(&self) -> bool {
        CHECKS.iter().any(|(check, ..)| self.is_on(*check))
    }

    /// Reads the options of `ngx.json`.
    ///
    /// # Errors
    ///
    /// Returns a message for a value that the official command rejects.
    pub fn read(json: &Value) -> Result<Self, String> {
        let get = |json: &Value, key: &str| json.get(key).filter(|v| !v.is_null()).cloned();
        let flag = |key: &str| match get(json, key) {
            None => Ok(false),
            Some(Value::Bool(on)) => Ok(on),
            Some(_) => Err(format!("\"{key}\" must be true or false")),
        };
        let mut out = CheckOptions {
            strict_unclaimed_event_names: flag("strictUnclaimedEventNames")?,
            enable_template_source_locations: flag("enableTemplateSourceLocations")?,
            normalize_icus: flag("i18nNormalizeLineEndingsInICUs")?,
            eager_by_default: match get(json, "defaultChangeDetection") {
                None => false,
                Some(Value::String(s)) if s == "onPush" => false,
                Some(Value::String(s)) if s == "eager" => true,
                Some(_) => {
                    return Err("\"defaultChangeDetection\" must be onPush or eager.".to_string());
                }
            },
            ..CheckOptions::default()
        };
        let Some(extended) = get(json, "extendedDiagnostics") else {
            return Ok(out);
        };
        let Value::Object(options) = &extended else {
            return Err("\"extendedDiagnostics\" must be an object".to_string());
        };
        if let Some(key) = options
            .keys()
            .find(|k| !matches!(k.as_str(), "defaultCategory" | "checks"))
        {
            return Err(format!(
                "unknown option \"extendedDiagnostics.{key}\" (expected defaultCategory, checks)"
            ));
        }
        let category = |value: &Value, what: &str| match value.as_str() {
            Some("warning") => Ok(Category::Warning),
            Some("error") => Ok(Category::Error),
            Some("suppress") => Ok(Category::Suppress),
            _ => Err(format!(
                "\"extendedDiagnostics.{what}\" must be warning, error or suppress"
            )),
        };
        if let Some(value) = get(&extended, "defaultCategory") {
            out.default_category = category(&value, "defaultCategory")?;
        }
        match get(&extended, "checks") {
            None => {}
            Some(Value::Object(checks)) => {
                for (name, value) in &checks {
                    let Some((check, ..)) = CHECKS.iter().find(|(_, n, _)| n == name) else {
                        let names: Vec<&str> = CHECKS.iter().map(|c| c.1).collect();
                        return Err(format!(
                            "unknown check \"extendedDiagnostics.checks.{name}\" (expected {})",
                            names.join(", ")
                        ));
                    };
                    out.categories[*check as usize] =
                        Some(category(value, &format!("checks.{name}"))?);
                }
            }
            Some(_) => return Err("\"extendedDiagnostics.checks\" must be an object".to_string()),
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{CHECKS, Category, Check, CheckOptions};
    use serde_json::json;

    #[test]
    fn the_table_is_in_the_order_of_the_checks() {
        for (i, (check, _, code)) in CHECKS.iter().enumerate() {
            assert_eq!(*check as usize, i);
            assert_eq!(check.code(), *code);
        }
    }

    #[test]
    fn a_check_has_its_own_category_or_the_default_one() {
        let options = CheckOptions::read(&json!({"extendedDiagnostics": {
            "defaultCategory": "suppress",
            "checks": {"unusedLetDeclaration": "error"},
        }}))
        .unwrap();
        assert_eq!(
            options.category(Check::UnusedLetDeclaration),
            Category::Error
        );
        assert!(!options.is_on(Check::InvalidBananaInBox));
        assert!(options.is_any_on());
        assert!(CheckOptions::default().is_on(Check::InvalidBananaInBox));
    }
}
