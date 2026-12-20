//! Resolution of `hostDirectives`: which directives a directive applies to its
//! elements, the checks of its entries, and their de-duplication on a node.

use std::sync::Arc;

use crate::diagnostics::Problem;
use crate::metadata::{DirectiveMeta, HostDirectiveConfig, LibraryMeta, OrderedMap};
use crate::program::{ClassRef, Library, Program};
use crate::scanner::{ConstExpr, ExprKind};

/// A host directive of a directive, with what its hosts expose.
#[derive(Clone)]
pub struct HostDirectiveUse {
    pub meta: Arc<DirectiveMeta>,
    /// The exposed name of each public name.
    pub inputs: OrderedMap,
    /// The exposed name of each public name.
    pub outputs: OrderedMap,
}

/// The prefix and the name of `Foo` or `p.Foo`.
fn reference(e: &ConstExpr) -> Option<(Option<&str>, &str)> {
    match &e.kind {
        ExprKind::Identifier { prefix, name } => Some((prefix.as_deref(), name)),
        ExprKind::PropertyAccess { target, name } => match &target.kind {
            ExprKind::Identifier { name: p, .. } => Some((Some(p), name)),
            _ => None,
        },
        _ => None,
    }
}

/// Resolves the host directives of the directives of a program.
pub(crate) struct Resolver<'a> {
    pub program: &'a Program,
    pub meta_of: &'a mut dyn FnMut(&Arc<Library>) -> Arc<LibraryMeta>,
}

fn same(a: &DirectiveMeta, b: &DirectiveMeta) -> bool {
    a.class.class.same(&b.class.class)
}

impl Resolver<'_> {
    /// The directive that an entry names, or `None` when it names something else.
    pub fn directive_of(&mut self, config: &HostDirectiveConfig) -> Option<Arc<DirectiveMeta>> {
        let (prefix, name) = reference(&config.directive)?;
        let decl = self.program.resolve(&config.unit, name, prefix).ok()??;
        let meta = (self.meta_of)(&decl.library);
        meta.directives
            .iter()
            .find(|d| d.name() == decl.name)
            .map(Arc::clone)
    }

    /// The host directives of a directive and theirs, in application order:
    /// each one after its own host directives, as often as it is reached.
    /// Entries that [`Resolver::validate`] reports are skipped.
    pub fn resolve(&mut self, directive: &Arc<DirectiveMeta>) -> Vec<HostDirectiveUse> {
        let mut out = Vec::new();
        self.collect(directive, &mut out, &mut vec![Arc::clone(directive)]);
        out
    }

    fn collect(
        &mut self,
        directive: &DirectiveMeta,
        out: &mut Vec<HostDirectiveUse>,
        path: &mut Vec<Arc<DirectiveMeta>>,
    ) {
        for config in &directive.host_directives {
            let Some(meta) = self
                .directive_of(config)
                .filter(|m| !m.is_component() && !path.iter().any(|d| same(d, m)))
            else {
                continue;
            };
            path.push(Arc::clone(&meta));
            self.collect(&meta, out, path);
            path.pop();
            out.push(HostDirectiveUse {
                meta,
                inputs: config.inputs.clone(),
                outputs: config.outputs.clone(),
            });
        }
    }

    fn reaches(
        &mut self,
        from: &DirectiveMeta,
        target: &DirectiveMeta,
        seen: &mut Vec<ClassRef>,
    ) -> bool {
        for config in &from.host_directives {
            let Some(meta) = self.directive_of(config) else {
                continue;
            };
            if same(&meta, target) {
                return true;
            }
            let class = &meta.class.class;
            if !seen.iter().any(|s| s.same(class)) {
                seen.push(class.clone());
                if self.reaches(&meta, target, seen) {
                    return true;
                }
            }
        }
        false
    }

    /// Reports the invalid entries that the class of `directive` declares.
    pub fn validate(&mut self, directive: &DirectiveMeta, problems: &mut Vec<Problem>) {
        let info = directive.class.info();
        let start = info
            .annotations
            .iter()
            .map(|a| a.offset)
            .fold(info.offset, usize::min);
        for config in &directive.host_directives {
            // The class that declares an inherited entry reports it.
            let (unit, offset) = match &config.listed_by {
                Some((unit, offset)) => (unit, *offset),
                None => (&config.unit, config.offset),
            };
            if !Arc::ptr_eq(unit, directive.class.unit()) || offset < start || offset > info.end {
                continue;
            }
            let at = &config.directive;
            let offset = match config.listed_by {
                Some(_) => offset,
                None => at.offset,
            };
            let mut error = |message: String| problems.push(Problem::error(unit, offset, message));
            let Some(meta) = self.directive_of(config) else {
                let name = reference(at).map_or(&config.unit.source[at.offset..at.end], |r| r.1);
                error(format!(
                    "{name} must be a standalone directive to be used as a host directive"
                ));
                continue;
            };
            let name = meta.name();
            if meta.is_component() {
                error(format!("Host directive {name} cannot be a component"));
            }
            if same(&meta, directive) || self.reaches(&meta, directive, &mut Vec::new()) {
                error(format!(
                    "Host directive {name} applies {} again (circular host directives)",
                    directive.name()
                ));
            }
            let mut exposed: Vec<&str> = Vec::new();
            let inputs: Vec<(&str, &str)> = meta
                .inputs
                .iter()
                .map(|i| (&*i.class_property_name, &*i.binding_property_name))
                .collect();
            let outputs: Vec<(&str, &str)> = meta
                .outputs
                .iter()
                .map(|o| (&*o.class_property_name, &*o.binding_property_name))
                .collect();
            for (kind, names, bindings) in [
                ("input", &config.inputs, &inputs),
                ("output", &config.outputs, &outputs),
            ] {
                for (public, alias) in &names.0 {
                    let mut matches = bindings.iter().filter(|b| b.1 == public).peekable();
                    if matches.peek().is_none() {
                        error(format!(
                            "Directive {name} does not have an {kind} with a public name of {public}."
                        ));
                    } else if kind == "input" {
                        exposed.extend(matches.map(|b| b.0));
                    }
                    if alias != public && bindings.iter().any(|b| b.1 == alias) {
                        error(format!(
                            "Cannot alias {kind} {public} of host directive {name} to {alias}, because it \
                             already has a different {kind} with the same public name."
                        ));
                    }
                }
            }
            let missing: Vec<String> = meta
                .inputs
                .iter()
                .filter(|i| i.required && !exposed.contains(&i.class_property_name.as_str()))
                .map(|i| format!("'{}'", i.binding_property_name))
                .collect();
            if !missing.is_empty() {
                error(format!(
                    "Required input{} {} from host directive {name} must be exposed.",
                    if missing.len() == 1 { "" } else { "s" },
                    missing.join(", ")
                ));
            }
        }
    }
}

/// Merges `names` into `target`; each public name exposed under another name
/// is reported once per host directive.
fn merge(
    names: &OrderedMap,
    target: &mut OrderedMap,
    is_input: bool,
    place: (usize, usize),
    conflicts: &mut Vec<Conflict>,
) {
    for (public, alias) in &names.0 {
        let Some(existing) = target.get(public) else {
            target.set(public, alias.clone());
            continue;
        };
        if existing == alias {
            continue;
        }
        let known = conflicts
            .iter()
            .position(|c| c.place == place && c.is_input == is_input && c.public == *public);
        let index = known.unwrap_or_else(|| {
            conflicts.push(Conflict {
                place,
                is_input,
                public: public.clone(),
                aliases: vec![existing.to_string()],
            });
            conflicts.len() - 1
        });
        let aliases = &mut conflicts[index].aliases;
        if !aliases.contains(alias) {
            aliases.push(alias.clone());
        }
    }
}

/// An input or output that the host directives of a node expose under several names.
struct Conflict {
    place: (usize, usize),
    is_input: bool,
    public: String,
    aliases: Vec<String>,
}

/// The index of a host directive among those of its host, and what the node exposes of it.
pub(crate) type Merged = (usize, HostDirectiveUse);

/// Removes the repeated host directives of the directives that match a node.
///
/// `groups` has the resolved host directives of each matched directive. Every
/// directive applies once, where it is first reached, and exposes what all its
/// hosts expose; one that also matches the node itself does not apply as a host
/// directive. The messages of the conflicts are added to `errors`.
pub(crate) fn dedupe(
    matched: &[&DirectiveMeta],
    groups: &[Vec<&HostDirectiveUse>],
    errors: &mut Vec<String>,
) -> Vec<Vec<Merged>> {
    let mut out: Vec<Vec<Merged>> = groups.iter().map(|_| Vec::new()).collect();
    let mut conflicts = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        for (index, used) in group.iter().enumerate() {
            if matched.iter().any(|m| same(m, &used.meta)) {
                continue;
            }
            let place = out.iter().enumerate().find_map(|(g, l)| {
                let i = l.iter().position(|(_, u)| same(&u.meta, &used.meta))?;
                Some((g, i))
            });
            let Some(place) = place else {
                out[g].push((index, (*used).clone()));
                continue;
            };
            let into = &mut out[place.0][place.1].1;
            merge(&used.inputs, &mut into.inputs, true, place, &mut conflicts);
            merge(
                &used.outputs,
                &mut into.outputs,
                false,
                place,
                &mut conflicts,
            );
        }
    }
    for c in conflicts {
        let meta = &out[c.place.0][c.place.1].1.meta;
        let property = if c.is_input {
            meta.input_by_binding(&c.public)
                .map(|i| &i.class_property_name)
        } else {
            meta.output_by_binding(&c.public)
                .map(|o| &o.class_property_name)
        };
        let aliases: Vec<String> = c.aliases.iter().map(|a| format!("\"{a}\"")).collect();
        errors.push(format!(
            "{} declared in {}.{} is exposed under the following conflicting names: {}. An {} can only be \
             exposed under a single name.",
            if c.is_input { "Input" } else { "Output" },
            meta.name(),
            property.unwrap_or(&c.public),
            aliases.join(", "),
            if c.is_input { "input" } else { "output" },
        ));
    }
    out
}
