//! The uses of `super` in the text of a class.
//!
//! JavaScript has `super` in a method and in the arrows inside it, not in a generator.
//! Which one a use ends up in is known only when the text around it is whole: a
//! production `async` body without an `await` is an arrow, and the initializer of a
//! `late` local is written again at each read, which a generator may do. So a use is
//! written with a mark before it. A body that becomes a generator has its uses replaced
//! by calls of methods that the class gets for them ([`SuperUses::suspend`]), as the DDC
//! does (`_superHelpers`); the others lose the mark ([`SuperUses::finish`]).
//!
//! The call is not a virtual one: it reads the method from the class that the text
//! belongs to ([`SuperUses::start`]). An application of a mixin has its own class, and
//! its own `super`. The key of the method has a space, so that it is not that of a
//! member of the program.

use std::cell::RefCell;
use std::collections::HashMap;

/// On both sides of the number of a marked use. Here and in [`END`]: a control
/// character that no other emitted text has, and that string literals escape.
const MARK: char = '\u{3}';
/// After the value of a marked write.
const END: char = '\u{5}';

struct SuperUse {
    /// The text after the mark, up to the arguments: `super.g`, `super.m(`,
    /// `super.s = `.
    source: String,
    /// The number of arguments; `None` for a read.
    arguments: Option<usize>,
    /// A generator calls its helper.
    suspended: bool,
}

#[derive(Default)]
struct Uses {
    /// The JavaScript name of the class.
    home: String,
    /// What the keys of its helpers start with.
    key: &'static str,
    uses: Vec<SuperUse>,
    numbers: HashMap<(String, Option<usize>), usize>,
}

/// The uses of `super` of the class being emitted.
#[derive(Default)]
pub struct SuperUses(RefCell<Uses>);

impl SuperUses {
    /// What is emitted from now on belongs to a class that has the name `home` in its
    /// own text. The keys of its helpers start with `key`.
    pub fn start(&self, home: String, key: &'static str) {
        *self.0.borrow_mut() = Uses {
            home,
            key,
            ..Uses::default()
        };
    }

    /// `super{access}`, read.
    pub fn read(&self, access: &str) -> String {
        self.mark(format!("super{access}"), None)
    }

    /// `super{access}({arguments})`.
    pub fn call(&self, access: &str, arguments: &[String]) -> String {
        let source = self.mark(format!("super{access}("), Some(arguments.len()));
        format!("{source}{})", arguments.join(", "))
    }

    /// `super{access} = {value}`, an assignment expression.
    pub fn write(&self, access: &str, value: &str) -> String {
        let source = self.mark(format!("super{access} = "), Some(1));
        format!("{source}{value}{END}")
    }

    fn mark(&self, source: String, arguments: Option<usize>) -> String {
        let mut state = self.0.borrow_mut();
        let Uses { uses, numbers, .. } = &mut *state;
        let n = *(numbers.entry((source.clone(), arguments))).or_insert_with(|| {
            uses.push(SuperUse {
                source: source.clone(),
                arguments,
                suspended: false,
            });
            uses.len() - 1
        });
        format!("{MARK}{n}{MARK}{source}")
    }

    /// The body `text` of a generator, without `super`.
    pub fn suspend(&self, text: &str) -> String {
        if !text.contains(MARK) {
            return text.to_string();
        }
        let mut state = self.0.borrow_mut();
        let Uses {
            home, key, uses, ..
        } = &mut *state;
        let mut parts = text.split(MARK);
        let mut out = parts.next().unwrap_or_default().to_string();
        while let (Some(n), Some(rest)) = (parts.next(), parts.next()) {
            let u = &mut uses[n.parse::<usize>().expect("the number of a use")];
            u.suspended = true;
            let rest = rest.strip_prefix(&*u.source).expect("the marked text");
            let comma = if u.arguments > Some(0) { ", " } else { "" };
            out.push_str(&format!("{home}.prototype[\"{key} {n}\"].call(this{comma}"));
            if u.arguments.is_none() {
                out.push(')');
            }
            // The value of a write ends after the uses inside it.
            out.push_str(&rest.replace(END, ")"));
        }
        out
    }

    /// The members `text` of the class without marks, and the helpers that its
    /// generators call, one in each line after `indent`.
    pub fn finish(&self, text: String, indent: &str) -> (String, String) {
        if self.0.borrow().uses.is_empty() {
            return (text, String::new());
        }
        let mut out = String::with_capacity(text.len());
        for (i, part) in text.split(MARK).enumerate() {
            // The odd ones are the numbers.
            if i % 2 == 0 {
                out.extend(part.split(END));
            }
        }
        let mut helpers = String::new();
        let Uses { key, uses, .. } = self.0.take();
        for (n, u) in uses.iter().enumerate().filter(|(_, u)| u.suspended) {
            let source = &u.source;
            let parameters: Vec<String> = (0..u.arguments.unwrap_or(0))
                .map(|i| format!("a{i}"))
                .collect();
            let parameters = parameters.join(", ");
            let close = if source.ends_with('(') { ")" } else { "" };
            helpers.push_str(&format!(
                "{indent}\"{key} {n}\"({parameters}) {{ return {source}{parameters}{close}; }}\n"
            ));
        }
        (out, helpers)
    }
}

/// A use in `text` was left as it was written: no class finished it.
pub fn has_marks(text: &str) -> bool {
    text.contains([MARK, END])
}

#[cfg(test)]
mod tests {
    use super::SuperUses;

    #[test]
    fn a_use_becomes_a_helper_only_in_a_generator() {
        let uses = SuperUses::default();
        uses.start("C".to_string(), "super");
        let inner = uses.write(".s", &uses.call(".n", &[]));
        let plain = uses.call(".m", &["1".to_string(), inner]);
        assert_eq!(
            uses.finish(plain, ""),
            ("super.m(1, super.s = super.n())".to_string(), String::new())
        );
        uses.start("C".to_string(), "super");
        let (read, write) = (uses.read("[x]"), uses.write(".s", &uses.read(".g")));
        let call = uses.call(".m", &["1".to_string(), uses.call(".n", &[])]);
        let body = uses.suspend(&format!("yield {read} + {call}; {write};"));
        // The mark of a hoisted field (`crate::accessor_inline`) is not one of these.
        let (text, helpers) = uses.finish(format!("{read}; \u{1}0\u{1}; {body}"), " ");
        assert_eq!(
            text,
            "super[x]; \u{1}0\u{1}; yield C.prototype[\"super 0\"].call(this) + \
             C.prototype[\"super 4\"].call(this, 1, C.prototype[\"super 3\"].call(this)); \
             C.prototype[\"super 2\"].call(this, C.prototype[\"super 1\"].call(this));"
        );
        assert_eq!(
            helpers,
            " \"super 0\"() { return super[x]; }\n \
             \"super 1\"() { return super.g; }\n \
             \"super 2\"(a0) { return super.s = a0; }\n \
             \"super 3\"() { return super.n(); }\n \
             \"super 4\"(a0, a1) { return super.m(a0, a1); }\n"
        );
    }
}
