//! What templates and queries need to know about the members of a class.

use std::sync::LazyLock;

use regex::Regex;

use crate::compat::iterable_element_type;
use crate::metadata::{ClassMeta, DirectiveMeta, QueryMeta};
use crate::names::trim;
use crate::scanner::{DirectiveKind, MethodKind};

fn pattern(p: &str) -> Regex {
    Regex::new(p).expect("the pattern is valid")
}

static QUERY_LIST: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(?:[A-Za-z_$][0-9A-Za-z_$]*\.)?QueryList\s*<([^\n\r]*)>\??$"));
static ELEMENT_REF: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"^(?:[A-Za-z_$][0-9A-Za-z_$]*\.)?ElementRef\s*<([^\n\r]*)>$"));

/// The declared type of an instance member, or the type its initializer shows.
pub(super) fn member_type(class: &ClassMeta, name: &str) -> Option<String> {
    let info = class.info();
    if let Some(f) = info.fields.iter().find(|f| f.name == name && !f.is_static) {
        if f.ty.is_some() {
            return f.ty.clone();
        }
        let (callee, arguments, _) = f.initializer_call()?;
        let ty = match callee.as_str() {
            "signal" | "model" | "model.required" | "linkedSignal" => "WritableSignal",
            "computed" | "input" | "input.required" => "Signal",
            _ => return None,
        };
        return Some(format!("{ty}{}", arguments.unwrap_or("")));
    }
    let method = info
        .methods
        .iter()
        .find(|m| m.name == name && !m.is_static && m.kind != MethodKind::Setter)?;
    method.return_type.clone()
}

/// Whether the member is known to hold a writable signal.
pub(super) fn is_writable_signal(class: &ClassMeta, name: &str) -> bool {
    member_type(class, name).is_some_and(|t| {
        (t.starts_with("WritableSignal") || t.starts_with("ModelSignal"))
            && !trim(&t).ends_with('?')
    })
}

/// Whether the member is known not to hold a signal.
pub(super) fn is_plain(class: &ClassMeta, name: &str) -> bool {
    member_type(class, name).is_some_and(|t| {
        !["WritableSignal", "ModelSignal", "Signal", "InputSignal"]
            .iter()
            .any(|p| t.starts_with(p))
            && !matches!(t.as_str(), "dynamic" | "Object" | "Object?")
    })
}

fn query_member_type(class: &ClassMeta, q: &QueryMeta) -> Option<String> {
    let info = class.info();
    let ty = q.member_type.clone().or_else(|| {
        if let Some(f) = info
            .fields
            .iter()
            .find(|f| f.name == q.property_name && !f.is_static)
        {
            return f.ty.clone();
        }
        let is_setter = |m: &&crate::scanner::Method| {
            m.name == q.property_name
                && !m.is_static
                && m.kind == MethodKind::Setter
                && !m.parameters.is_empty()
        };
        info.methods.iter().find(is_setter)?.parameters[0]
            .ty
            .clone()
    })?;
    Some(trim(&ty).to_string())
}

/// The type of the values a query collects.
pub(super) fn query_result_type(m: &DirectiveMeta, q: &QueryMeta) -> String {
    let Some(t) = query_member_type(&m.class, q).filter(|t| !t.is_empty()) else {
        return "Object?".to_string();
    };
    if q.first {
        return t.strip_suffix('?').unwrap_or(&t).to_string();
    }
    if let Some(element) = iterable_element_type(&t).filter(|_| m.is_compat) {
        return element;
    }
    QUERY_LIST
        .captures(&t)
        .map_or_else(|| "Object?".to_string(), |m| trim(&m[1]).to_string())
}

/// The statement that stores the result of a query in `target`.
pub(super) fn query_assign(m: &DirectiveMeta, q: &QueryMeta, target: &str, list: &str) -> String {
    let ty = query_member_type(&m.class, q);
    if !q.first {
        let is_list = m.is_compat && !ty.is_some_and(|t| QUERY_LIST.is_match(&t));
        return format!(
            "{target} = {list}{};",
            if is_list { ".toList()" } else { "" }
        );
    }
    if ty.is_none_or(|t| t.ends_with('?') || t == "dynamic") {
        format!("{target} = {list}.firstOrNull;")
    } else {
        format!("{{ final v = {list}.firstOrNull; if (v != null) {target} = v; }}")
    }
}

/// The type argument of an `ElementRef<...>`.
pub(super) fn element_ref_argument(ty: &str) -> Option<String> {
    ELEMENT_REF.captures(ty).map(|m| trim(&m[1]).to_string())
}

/// The class of `package:web` that a reference to an element has.
pub(super) fn web_element_class(tag: &str, namespace: Option<&str>) -> &'static str {
    let tag = tag.to_lowercase();
    if namespace == Some("svg") {
        return if tag == "svg" {
            "SVGSVGElement"
        } else {
            "Element"
        };
    }
    match tag.as_str() {
        "a" => "HTMLAnchorElement",
        "area" => "HTMLAreaElement",
        "audio" => "HTMLAudioElement",
        "button" => "HTMLButtonElement",
        "canvas" => "HTMLCanvasElement",
        "div" => "HTMLDivElement",
        "form" => "HTMLFormElement",
        "iframe" => "HTMLIFrameElement",
        "input" => "HTMLInputElement",
        "image" => "HTMLImageElement",
        "media" => "HTMLMediaElement",
        "menu" => "HTMLMenuElement",
        "ol" => "HTMLOListElement",
        "option" => "HTMLOptionElement",
        "col" => "HTMLTableColElement",
        "row" => "HTMLTableRowElement",
        "select" => "HTMLSelectElement",
        "table" => "HTMLTableElement",
        "textarea" => "HTMLTextAreaElement",
        "ul" => "HTMLUListElement",
        "svg" => "SVGSVGElement",
        t if HTML_TAGS.split(' ').any(|x| x == t) => "HTMLElement",
        _ => "Element",
    }
}

/// The elements that AngularDart knows.
const HTML_TAGS: &str = "a abbr acronym address applet area article aside audio b base basefont bdi \
bdo bgsound big blockquote body br button canvas caption center cite code \
col colgroup command data datalist dd del details dfn dialog dir div dl \
dt element em embed fieldset figcaption figure font footer form h1 h2 h3 \
h4 h5 h6 head header hr i iframe img input ins kbd keygen label legend \
li link listing main map mark menu menuitem meta meter nav object ol \
optgroup option output p param picture pre progress q rp rt rtc ruby s \
samp script section select shadow small source span strong style sub summary \
sup table tbody td template textarea tfoot th thead time title tr track \
tt u ul var video wbr";

/// The class of `package:web` that the DOM event `name` has: `keydown.enter` is a
/// `keydown`.
pub(super) fn web_event_class(name: &str) -> &'static str {
    match name.split('.').next().unwrap_or("") {
        "animationend" | "animationiteration" | "animationstart" => "AnimationEvent",
        "blur" | "focus" | "focusin" | "focusout" => "FocusEvent",
        "click" | "contextmenu" | "dblclick" | "mousedown" | "mouseenter" | "mouseleave"
        | "mousemove" | "mouseout" | "mouseover" | "mouseup" => "MouseEvent",
        "compositionend" | "compositionstart" | "compositionupdate" => "CompositionEvent",
        "copy" | "cut" | "paste" => "ClipboardEvent",
        "drag" | "dragend" | "dragenter" | "dragleave" | "dragover" | "dragstart" | "drop" => {
            "DragEvent"
        }
        "gotpointercapture" | "lostpointercapture" | "pointercancel" | "pointerdown"
        | "pointerenter" | "pointerleave" | "pointermove" | "pointerout" | "pointerover"
        | "pointerup" => "PointerEvent",
        "input" => "InputEvent",
        "keydown" | "keypress" | "keyup" => "KeyboardEvent",
        "touchcancel" | "touchend" | "touchmove" | "touchstart" => "TouchEvent",
        "transitionend" => "TransitionEvent",
        "wheel" => "WheelEvent",
        _ => "Event",
    }
}

/// Whether the library of a class uses `package:web`, itself or through the
/// version of AngularDart that does.
pub(super) fn uses_package_web(m: &DirectiveMeta) -> bool {
    m.class.library.info.directives.iter().any(|d| {
        d.kind == DirectiveKind::Import
            && (d.uri.starts_with("package:web/")
                || d.uri.starts_with("package:ngx_next/compat/ngx_"))
    })
}

static TOP_TYPE: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\s*(Object\s*\??|dynamic)\s*$"));

/// Whether a type says nothing about the literal given to it.
pub(super) fn is_top_type(ty: &str) -> bool {
    TOP_TYPE.is_match(ty)
}

/// Whether a type names a class that is private to its library.
pub(super) fn has_private_name(ty: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut previous = ' ';
    let mut chars = ty.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '_'
            && !is_word(previous)
            && previous != '$'
            && chars.peek().is_some_and(|n| is_word(*n))
        {
            return true;
        }
        previous = c;
    }
    false
}

/// The code of the static member `name` of an AngularDart class.
pub(super) fn static_member(m: &DirectiveMeta, name: &str) -> Option<String> {
    let info = m.class.info();
    let is_static = m.is_compat
        && (info.fields.iter().any(|f| f.name == name && f.is_static)
            || info
                .methods
                .iter()
                .any(|x| x.name == name && x.is_static && x.kind != MethodKind::Setter));
    is_static.then(|| format!("{}.{name}", m.name()))
}

/// The attribute that `[attr.name.if]` of AngularDart adds when its value is
/// true. `None` for the binding of a value.
pub(super) fn conditional_attribute<'a>(m: &DirectiveMeta, name: &'a str) -> Option<&'a str> {
    name.strip_suffix(".if").filter(|_| m.is_compat)
}

const MODIFIER_KEYS: [&str; 4] = ["alt", "control", "meta", "shift"];

/// Whether `name` is a key event with a filter, as `keydown.shift.enter`.
fn is_key_event(name: &str) -> bool {
    let name = name.to_lowercase();
    let mut parts: Vec<&str> = name.split('.').collect();
    if parts.len() < 2 || !matches!(parts.remove(0), "keydown" | "keyup") {
        return false;
    }
    let has_key = parts.pop().is_some_and(|key| !key.is_empty());
    for known in ["code", "keycode"].iter().chain(&MODIFIER_KEYS) {
        if let Some(i) = parts.iter().position(|p| p == known) {
            parts.remove(i);
        }
    }
    has_key && parts.is_empty()
}

/// The name that the listeners of an AngularDart class give to an event: the
/// key is found by its code, and the modifiers that are not known are ignored.
pub(super) fn event_name(m: &DirectiveMeta, event: &str) -> String {
    if m.is_compat {
        key_code_event_name(event)
    } else {
        event.to_string()
    }
}

fn key_code_event_name(event: &str) -> String {
    let mut name = event.to_string();
    if !is_key_event(&name) {
        let mut parts: Vec<&str> = event.split('.').collect();
        if parts.len() < 3 {
            return name;
        }
        let last = parts.len() - 1;
        let mut i = 0;
        parts.retain(|part| {
            i += 1;
            i == 1 || i == last + 1 || MODIFIER_KEYS.contains(&part.to_lowercase().as_str())
        });
        name = parts.join(".");
        if !is_key_event(&name) {
            return event.to_string();
        }
    }
    name.replacen('.', ".keycode.", 1)
}

#[cfg(test)]
mod tests {
    use super::key_code_event_name;

    #[test]
    fn angular_dart_finds_keys_by_code() {
        for (event, name) in [
            ("click", "click"),
            ("keydown", "keydown"),
            ("keydown.enter", "keydown.keycode.enter"),
            ("KeyUp.Shift.Enter", "KeyUp.keycode.Shift.Enter"),
            ("keydown.ctrl.enter", "keydown.keycode.enter"),
            ("keydown.alt.ctrl.shift.a", "keydown.keycode.alt.shift.a"),
            ("keydown.code.a", "keydown.keycode.code.a"),
            ("keydown.", "keydown."),
            ("keydown.x.", "keydown.x."),
            ("keypress.enter", "keypress.enter"),
            ("a.b.c", "a.b.c"),
        ] {
            assert_eq!(key_code_event_name(event), name);
        }
    }
}
