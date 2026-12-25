//! The reads of an object that LLVM may move past the end of the object.
//!
//! The inline helpers read what never changes in an object (its class, the
//! length of a typed list) with `!invariant.load`, so that LLVM takes the load
//! out of loops. The mark holds only while the object lives, and LLVM does not
//! know that: it also moves the load down to the only use of its value, past the
//! collection that frees the object. The emitter asks [`crate::derived::Lasting`]
//! about each read whose text has such a load ([`ObjectReads::in_text`]). When
//! the number may be used later, [`pin`] gives it a use that LLVM can neither
//! remove nor move past a call, before the collection: the load stays above it,
//! and may still move up.

use super::context_helpers::{called, definitions};
use crate::hir::Type;
use std::collections::HashSet;

const MARK: &str = ", !invariant.load !{}";

/// The use that keeps the value `v` of type `ty` from being computed any later:
/// an empty instruction with a side effect, which costs no code. It touches only
/// memory that no load reads ([`EFFECT`]), so the loads around it stay free.
pub(crate) fn pin(v: u32, ty: Type) -> String {
    // `X`: the register of the target that holds a `double` or a vector.
    let floating = ty == Type::F64 || ty.is_vector();
    let register = if floating && !crate::target::is_wasm() {
        "X"
    } else {
        "r"
    };
    let ty = ty.llvm_ir();
    format!("  call void asm sideeffect \"\", \"{register}\"({ty} %v{v}) {EFFECT}\n")
}

/// The same for a constant: the branch that decides which value the function
/// returns stays before it.
pub(crate) fn hold() -> String {
    format!("  call void asm sideeffect \"\", \"\"() {EFFECT}\n")
}

/// `gc-leaf-function`: with the roots by maps, any other call is taken for one
/// that may collect, and gets a statepoint, which an `asm` cannot have.
const EFFECT: &str = "nounwind willreturn memory(inaccessiblemem: readwrite) \"gc-leaf-function\"";

/// Whether `line` is exactly what [`pin`] or [`hold`] write. The inventories
/// refuse any other `asm`: this one has no instruction, names no symbol and
/// gives no value.
pub(crate) fn is_empty_use(line: &str) -> bool {
    let operand = (line.trim())
        .strip_prefix("call void asm sideeffect \"\", \"")
        .and_then(|rest| rest.strip_suffix(EFFECT))
        .and_then(|rest| rest.strip_suffix(") "));
    let Some((register, operand)) = operand.and_then(|o| o.split_once("\"(")) else {
        return false;
    };
    if register.is_empty() {
        return operand.is_empty();
    }
    matches!(register, "r" | "X")
        && operand.rsplit_once(" %v").is_some_and(|(ty, v)| {
            !v.is_empty()
                && v.bytes().all(|b| b.is_ascii_digit())
                && [
                    Type::I64,
                    Type::I8,
                    Type::I1,
                    Type::F64,
                    Type::V4F32,
                    Type::V4I32,
                    Type::V2F64,
                ]
                .iter()
                .any(|t| t.llvm_ir() == ty)
        })
}

/// Whether the value of the marked load on line `at` of the helper `body` only
/// decides a branch with a call of the runtime in one arm. LLVM never removes
/// such a branch nor joins its arms, so the load stays where it is.
fn only_branches(body: &[&str], at: usize) -> bool {
    let Some((name, _)) = assignment(body[at]) else {
        return false;
    };
    let mut values = vec![name];
    let mut next = 0;
    while let Some(name) = values.get(next).copied() {
        next += 1;
        for line in body {
            let right = assignment(line).map_or(*line, |(_, right)| right);
            let reads = (right.split(|c: char| c == ',' || c == ')' || c.is_whitespace()))
                .any(|word| word == name);
            if !reads {
                continue;
            }
            match assignment(line) {
                Some((result, right))
                    if ["icmp ", "sext ", "zext "]
                        .iter()
                        .any(|i| right.starts_with(i)) =>
                {
                    values.push(result);
                }
                None if line.trim_start().starts_with("br i1 ") => {
                    let calls = |label: &str| {
                        let start = body.iter().position(|l| l.strip_suffix(':') == Some(label));
                        (body.iter().skip(start.map_or(body.len(), |s| s + 1)))
                            .take_while(|l| !l.ends_with(':'))
                            .any(|l| {
                                l.contains("call ")
                                    && l.contains("@dartforge_")
                                    && !l.contains("@dartforge_context(")
                            })
                    };
                    let arms: Vec<bool> = (line.split("label %").skip(1))
                        .map(|l| calls(l.trim_end_matches(", ").trim_end()))
                        .collect();
                    if arms.iter().filter(|c| **c).count() != 1 {
                        return false;
                    }
                }
                _ => return false,
            }
        }
    }
    true
}

/// The value that `line` defines and its right side.
fn assignment(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start();
    line.starts_with('%').then(|| line.split_once(" = "))?
}

/// Whether the marked load `line`, one of `lines`, reads an object. Its address
/// is then made from a handle, an integer; the thread context, which never
/// moves nor dies, is always a pointer.
fn reads_an_object(line: &str, lines: &[&str]) -> bool {
    let address = |right: &str| {
        let at = right.find("ptr %")? + 4;
        let rest = &right[at..];
        let end = rest.find([',', ' ', ')']).unwrap_or(rest.len());
        Some(rest[..end].to_string())
    };
    let mut wanted = assignment(line).and_then(|(_, right)| address(right));
    while let Some(name) = wanted {
        let Some((_, right)) = (lines.iter())
            .filter_map(|l| assignment(l))
            .find(|(n, _)| *n == name)
        else {
            // The context parameter of the function.
            return name != "%ctx" && name != "%df.ctx.in";
        };
        if right.starts_with("inttoptr ") {
            return true;
        }
        if !right.starts_with("getelementptr ") {
            // The context, or a pointer kept in it.
            return !(right.starts_with("load ptr") || right.contains("@dartforge_context()"));
        }
        wanted = address(right);
    }
    // A global.
    false
}

/// The helpers of a module that read objects with the mark.
#[derive(Default)]
pub(super) struct ObjectReads {
    helpers: HashSet<String>,
}

impl ObjectReads {
    /// `text`: the definitions of the helpers of the module.
    pub(super) fn new(text: &str) -> ObjectReads {
        let lines: Vec<&str> = text.lines().collect();
        let all = definitions(&lines);
        let mut marked: HashSet<&str> = HashSet::new();
        loop {
            let before = marked.len();
            for d in &all {
                let body = &lines[d.header + 1..d.end];
                if !marked.contains(d.name)
                    && body.iter().enumerate().any(|(at, l)| {
                        l.contains(MARK) && reads_an_object(l, body) && !only_branches(body, at)
                            || !called(l, &marked).is_empty()
                    })
                {
                    marked.insert(d.name);
                }
            }
            if marked.len() == before {
                break;
            }
        }
        ObjectReads {
            helpers: marked.into_iter().map(String::from).collect(),
        }
    }

    /// Whether the text of an instruction reads an object with the mark, by
    /// itself or in a helper.
    pub(super) fn in_text(&self, text: &str) -> bool {
        if text.contains(MARK) {
            let lines: Vec<&str> = text.lines().collect();
            if lines
                .iter()
                .any(|l| l.contains(MARK) && reads_an_object(l, &lines))
            {
                return true;
            }
        }
        text.match_indices("@df.").any(|(at, _)| {
            let name = &text[at + 1..];
            name.find('(')
                .is_some_and(|end| self.helpers.contains(&name[..end]))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_of_an_object_is_found_through_the_helpers() {
        let reads = ObjectReads::new(
            "define internal i64 @df.half(i64 %t) alwaysinline {\n\
             \x20 %n = call i64 @df.len(i64 %t)\n\
             \x20 %h = lshr i64 %n, 1\n\
             \x20 ret i64 %h\n}\n\
             define internal i64 @df.len(i64 %t) alwaysinline {\n\
             \x20 %a = add i64 %t, 14\n\
             \x20 %p = inttoptr i64 %a to ptr\n\
             \x20 %n = load i64, ptr %p, align 8, !invariant.load !{}\n\
             \x20 ret i64 %n\n}\n",
        );
        assert!(reads.in_text("  %v3 = call i64 @df.half(i64 %v1)\n"));
        assert!(!reads.in_text("  %v3 = call i64 @df.other(i64 %v1)\n"));
        // Without the mark, the load keeps its place by itself.
        let load = "  %p = inttoptr i64 %v1 to ptr\n  %v3 = load i64, ptr %p, align 8";
        assert!(!reads.in_text(load));
        assert!(reads.in_text(&format!("{load}{MARK}\n")));
    }

    /// The class of a box chooses between its number and the runtime.
    #[test]
    fn a_read_that_only_chooses_a_call_stays() {
        let helper = |other: &str| {
            ObjectReads::new(&format!(
                "define internal i64 @df.unbox(i64 %r) alwaysinline {{\n\
                 %p = inttoptr i64 %r to ptr\n\
                 %c = load i32, ptr %p, align 4, !invariant.load !{{}}\n\
                 %m = icmp eq i32 %c, 3\n\
                 br i1 %m, label %read, label %slow\n\
                 read:\n\
                 %q = getelementptr inbounds i8, ptr %p, i64 14\n\
                 %x = load i64, ptr %q, align 8\n\
                 ret i64 %x\n\
                 slow:\n\
                 {other}\n\
                 ret i64 %h\n}}\n"
            ))
        };
        let call = "  %v3 = call i64 @df.unbox(i64 %v1)\n";
        assert!(!helper("%h = call i64 @dartforge_unbox_int(i64 %r)").in_text(call));
        assert!(helper("%h = add i64 %r, 1").in_text(call));
        assert!(helper("%h = sext i32 %c to i64").in_text(call));
    }

    #[test]
    fn a_pin_is_no_collection_point() {
        for text in [pin(3, Type::I64), pin(3, Type::F64), hold()] {
            assert!(text.ends_with(" \"gc-leaf-function\"\n"), "{text}");
        }
    }

    #[test]
    fn the_thread_context_outlives_every_read() {
        let reads = ObjectReads::new(
            "define internal i64 @df.true() alwaysinline {\n\
             \x20 %ctx = call ptr @dartforge_context()\n\
             \x20 %p = getelementptr inbounds i8, ptr %ctx, i64 360\n\
             \x20 %r = load i64, ptr %p, align 8, !invariant.load !{}\n\
             \x20 ret i64 %r\n}\n",
        );
        assert!(!reads.in_text("  %v3 = call i64 @df.true()\n"));
        let inline = "  %p = getelementptr inbounds i8, ptr %ctx, i64 8\n  \
            %t = load ptr, ptr %p, align 8, !invariant.load !{}\n";
        assert!(!reads.in_text(inline));
    }
}
