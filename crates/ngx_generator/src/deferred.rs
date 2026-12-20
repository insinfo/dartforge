//! Finds the imports that only `@defer` blocks use, whose libraries can load
//! later.

use std::sync::Arc;

use crate::program::{Library, Program};
use crate::scanner::DirectiveKind;
use crate::scanner::lexer::{Tk, tokenize};

/// The entry of `imports` that names a directive or pipe.
#[derive(Clone)]
pub(crate) struct ImportRef {
    pub prefix: Option<String>,
    pub name: String,
    pub offset: usize,
    pub end: usize,
}

struct Identifier {
    unit: usize,
    offset: usize,
    name: String,
    /// Whether the identifier selects a member, as in `a.name`.
    member: bool,
}

/// Tracks the references to the names of each import of a library.
pub(crate) struct DeferredSymbolTracker<'a> {
    program: &'a Program,
    lib: &'a Arc<Library>,
    units: Vec<Arc<Library>>,
    identifiers: Vec<Identifier>,
    /// The index of each import directive and the references left, as indices
    /// of `identifiers`.
    imports: Vec<(usize, Vec<usize>)>,
}

impl<'a> DeferredSymbolTracker<'a> {
    pub fn new(program: &'a Program, lib: &'a Arc<Library>) -> Self {
        let mut units = vec![Arc::clone(lib)];
        units.extend(program.parts_of(lib));
        let mut identifiers = Vec::new();
        for (i, unit) in units.iter().enumerate() {
            scan(unit, i, &unit.source, 0, &mut identifiers);
        }
        DeferredSymbolTracker {
            program,
            lib,
            units,
            identifiers,
            imports: Vec::new(),
        }
    }

    /// The only import that provides a name.
    pub fn import_of(&self, name: &str, prefix: Option<&str>) -> Option<usize> {
        if prefix.is_none() && self.program.declares(self.lib, name) {
            return None;
        }
        let mut found = None;
        for (i, d) in self.lib.info.directives.iter().enumerate() {
            if d.kind != DirectiveKind::Import
                || d.prefix.as_deref() != prefix
                || d.deferred
                || !d.allows(name)
            {
                continue;
            }
            let Some(target) = self.program.load_directive(self.lib, d) else {
                continue;
            };
            if !self.program.exports(&target, name) {
                continue;
            }
            if found.is_some() {
                return None;
            }
            found = Some(i);
        }
        found
    }

    /// Records that the reference in `at`, an entry of `imports`, can go away.
    pub fn mark_candidate(&mut self, unit: &Arc<Library>, at: &ImportRef, import: usize) {
        let slot = match self.imports.iter().position(|(i, _)| *i == import) {
            Some(slot) => slot,
            None => {
                self.imports.push((import, self.references_of(import)));
                self.imports.len() - 1
            }
        };
        let symbol = self.lib.info.directives[import]
            .prefix
            .as_ref()
            .unwrap_or(&at.name);
        let found = self.identifiers.iter().position(|id| {
            Arc::ptr_eq(&self.units[id.unit], unit)
                && (at.offset..at.end).contains(&id.offset)
                && id.name == *symbol
        });
        if let Some(id) = found {
            self.imports[slot].1.retain(|r| *r != id);
        }
    }

    /// Whether nothing else refers to the names of an import.
    pub fn can_defer(&self, import: usize) -> bool {
        self.imports
            .iter()
            .any(|(i, references)| *i == import && references.is_empty())
    }

    fn references_of(&self, import: usize) -> Vec<usize> {
        let d = &self.lib.info.directives[import];
        let target = self.program.load_directive(self.lib, d);
        let names = |name: &str| match &d.prefix {
            Some(p) => p == name,
            None => {
                d.allows(name)
                    && target
                        .as_ref()
                        .is_some_and(|t| self.program.exports(t, name))
            }
        };
        let used = self
            .identifiers
            .iter()
            .enumerate()
            .filter(|(_, id)| !id.member && names(&id.name));
        used.map(|(i, _)| i).collect()
    }
}

fn scan(unit: &Library, index: usize, source: &str, base: usize, out: &mut Vec<Identifier>) {
    let tokens = tokenize(source);
    for i in 0..tokens.eof_index {
        let offset = base + tokens.starts[i] as usize;
        match tokens.kinds[i] {
            Tk::Identifier => {
                if base == 0
                    && unit
                        .info
                        .directives
                        .iter()
                        .any(|d| (d.offset..d.end).contains(&offset))
                {
                    continue;
                }
                let previous = i.checked_sub(1).map(|p| tokens.kinds[p]);
                let member = matches!(
                    previous,
                    Some(Tk::Dot | Tk::QuestionDot | Tk::DotDot | Tk::QuestionDotDot)
                );
                out.push(Identifier {
                    unit: index,
                    offset,
                    name: tokens.lexeme(i).to_string(),
                    member,
                });
            }
            Tk::String => {
                interpolations(tokens.lexeme(i), |start, text| {
                    scan(unit, index, text, offset + start, out)
                });
            }
            _ => {}
        }
    }
}

/// Calls `f` with the code interpolated in a string literal.
fn interpolations(literal: &str, mut f: impl FnMut(usize, &str)) {
    if literal.starts_with(['r', 'R']) {
        return;
    }
    let b = literal.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        match (b[i], b[i + 1]) {
            (b'\\', _) => i += 2,
            (b'$', b'{') => {
                let (mut depth, mut j) = (1, i + 2);
                while j < b.len() && depth > 0 {
                    depth += i32::from(b[j] == b'{') - i32::from(b[j] == b'}');
                    j += 1;
                }
                f(i + 2, &literal[i + 2..j - 1]);
                i = j;
            }
            (b'$', c) if c == b'_' || c.is_ascii_alphabetic() => {
                let rest = &literal[i + 1..];
                let end = rest
                    .find(|c: char| c != '_' && !c.is_ascii_alphanumeric())
                    .unwrap_or(rest.len());
                f(i + 1, &rest[..end]);
                i += 1 + end;
            }
            _ => i += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::interpolations;

    #[test]
    fn finds_interpolated_code() {
        let mut found = Vec::new();
        interpolations(r"'a $name ${x.y} \$no'", |at, text| {
            found.push((at, text.to_string()))
        });
        assert_eq!(found, [(4, "name".to_string()), (11, "x.y".to_string())]);
    }
}
