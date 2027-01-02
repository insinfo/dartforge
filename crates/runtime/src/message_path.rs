// The way from a message to the object that it may not carry, which the refusal tells, as
// `RetainingPath` of the VM (`runtime/vm/object_graph_copy.cc`): a line for each object, from
// the one that holds the refused object to the message itself.
//
// It is only looked for after the refusal. What it needs beyond the heap comes from a program
// that imports `dart:isolate`: the names of the fields of each class (the `N` lines of the RTI
// table) and, for each closure, its function and the names of its variables
// (`hir::ClosurePlace`).

thread_local! {
    /// The names of the fields of a class, by position; `-` for one that the way does not name.
    static FIELD_NAMES: RefCell<HashMap<i64, String>> = RefCell::new(HashMap::default());
}

/// What [`dartforge_register_closure_place`] registered, by code.
fn closure_places() -> &'static std::sync::RwLock<HashMap<i64, String>> {
    static T: std::sync::OnceLock<std::sync::RwLock<HashMap<i64, String>>> =
        std::sync::OnceLock::new();
    T.get_or_init(Default::default)
}

/// Registers where the closures with the code `code` come from: lines with the URI of the
/// library, the name of the function (empty for the function of a method, which has a text of
/// its own) and the names of the variables, in the order of the context. The code of a reload
/// may be where that of another closure was.
///
/// # Safety
/// `ptr` points to `len` readable UTF-8 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dartforge_register_closure_place(
    code: *const u8,
    ptr: *const u8,
    len: i64,
) {
    let len = usize::try_from(len).expect("invalid length");
    // SAFETY: guaranteed by the caller (a module constant).
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let text = std::str::from_utf8(bytes).expect("the place of a closure in UTF-8");
    let code = code as usize as i64;
    let known = |places: &HashMap<i64, String>| places.get(&code).is_some_and(|t| t == text);
    if !known(&*closure_places().read().unwrap_or_else(|e| e.into_inner())) {
        let mut places = closure_places().write().unwrap_or_else(|e| e.into_inner());
        places.insert(code, text.to_string());
    }
}

/// A step of the walk.
#[derive(Clone, Copy)]
enum WayStep {
    Object(i64),
    /// The variables of one scope of a closure, by its first bit ([`crate::layout::turn`]): a
    /// context of the VM.
    Scope(i64, u32),
}

/// The way from the message `root` to the object `refused` of this isolate ([`way_to`]).
/// `outside`: of a message that leaves the isolate group.
fn way_to_refused(root: i64, refused: i64, outside: bool) -> String {
    // No weak object holds what already died.
    HEAP.with(|heap| heap.borrow_mut().arc_settle());
    // The text of a closure reads the heap again.
    HEAP.with(|heap| way_to(&heap.borrow(), root, refused, outside))
}

/// The way from `root` to `target`; empty when they are the same, or there is none. The
/// objects go in the order of the VM: the last one that an object holds first, and each one
/// by the first object that was seen with it.
fn way_to(heap: &Heap, root: i64, target: i64, outside: bool) -> String {
    use crate::layout::cid;
    /// A new step for `x`, if it is an object that nothing found before.
    fn find(
        heap: &Heap,
        seen: &mut crate::hash::HashSet<i64>,
        steps: &mut Vec<(WayStep, usize)>,
        by: usize,
        x: i64,
    ) {
        if crate::layout::is_object(x) && !heap.is_static(x) && seen.insert(x) {
            steps.push((WayStep::Object(x), by));
        }
    }
    // What may hold the target. A message in the group carries what the isolates share as it
    // is; one that leaves it enters all that it copies, constants too.
    let enters = |h: i64| {
        if !outside {
            return !shared_in_the_vm(heap, h) && !is_unsendable(heap, h);
        }
        let class = i64::from(heap.class(h));
        let kept = [i64::from(cid::CLOSURE), i64::from(cid::RECORD), TYPE_CLASS];
        !kept.contains(&class)
            && (class < crate::layout::FIRST_FREE_CID
                || OUTSIDE.with(|o| matches!(o.borrow().get(&class), Some(Outside::Goes))))
    };
    let mut seen = crate::hash::HashSet::default();
    seen.insert(root);
    // Each step and the one that found it.
    let mut steps = vec![(WayStep::Object(root), 0)];
    let mut pending = vec![0];
    while let Some(i) = pending.pop() {
        let from = steps.len();
        match steps[i].0 {
            WayStep::Object(h) if h == target => return told_way(heap, &steps, i, target),
            WayStep::Object(h) if !enters(h) => {}
            WayStep::Object(h) if heap.closure(h).is_some() => {
                steps.push((WayStep::Scope(h, 0), i));
            }
            WayStep::Object(h) => {
                heap.visit_body_references(h, &mut |x| find(heap, &mut seen, &mut steps, i, x));
                if let Some(&x) = heap.weak_refs.get(&h) {
                    find(heap, &mut seen, &mut steps, i, x);
                }
                if let Some(&(key, value)) = heap.ephemerons.get(&h) {
                    find(heap, &mut seen, &mut steps, i, key);
                    find(heap, &mut seen, &mut steps, i, value);
                }
            }
            WayStep::Scope(h, first) => {
                let (_, variables, next) = scope_variables(heap, h, first);
                if let Some(next) = next {
                    steps.push((WayStep::Scope(h, next), i));
                }
                for x in variables {
                    find(heap, &mut seen, &mut steps, i, x);
                }
            }
        }
        pending.extend(from..steps.len());
    }
    String::new()
}

/// The scope of closure `h` whose first bit is `from`: the position of its first variable, the
/// values of its variables (0 for what is no object), and where the next scope out starts.
fn scope_variables(heap: &Heap, h: i64, from: u32) -> (usize, Vec<i64>, Option<u32>) {
    use crate::layout::cid;
    let in_cell = |x: i64| {
        if !crate::layout::is_object(x) || heap.is_static(x) || heap.class(x) != cid::CELL {
            return x;
        }
        match heap.cell(x) {
            (value, true) => value,
            _ => 0,
        }
    };
    let (x, is_ref) = function_of_closure(heap, h).context;
    if !is_ref || !crate::layout::is_object(x) {
        return (0, Vec::new(), None);
    }
    if heap.is_static(x) || heap.class(x) != cid::CONTEXT {
        // The only variable is in the place of the context.
        return (0, vec![in_cell(x)], None);
    }
    let context = heap.object(x).expect("live context");
    let (positions, next) = crate::layout::turn(scopes_of(heap, x), from, context.len());
    let first = positions.start;
    let values = positions
        .map(|k| match context.field(k) {
            (value, true) => in_cell(value),
            _ => 0,
        })
        .collect();
    (first, values, next)
}

/// How long the text of a way gets, in bytes. The VM has no limit, and a message of some
/// thousands of records inside each other takes all its memory: each line has the whole text
/// of its record.
const LONGEST_WAY: usize = 1 << 24;

/// The lines of the way that ends at step `at`, which is `target`.
fn told_way(heap: &Heap, steps: &[(WayStep, usize)], mut at: usize, target: i64) -> String {
    let mut text = String::new();
    // What the next object of the way holds and, when it is a closure, in which scope.
    let (mut held, mut scope) = (target, None);
    while at != 0 {
        at = steps[at].1;
        match steps[at].0 {
            WayStep::Scope(_, first) => scope = scope.or(Some(first)),
            WayStep::Object(h) => {
                let (place, library) = match scope.take() {
                    Some(first) => place_in_closure(heap, h, first, held),
                    None => place_in_object(heap, h, held),
                };
                text.push_str(&format!(" <- {place}"));
                if let Some(library) = library {
                    text.push_str(&format!(" (from {library})"));
                }
                text.push('\n');
                if text.len() > LONGEST_WAY {
                    text.push_str(" <- ...\n");
                    return text;
                }
                held = h;
            }
        }
    }
    text
}

/// What the way says of closure `h`, whose scope with the first bit `from` holds `held`, and
/// its library. Nothing registers those of the SDK.
fn place_in_closure(heap: &Heap, h: i64, from: u32, held: i64) -> (String, Option<String>) {
    let code = function_of_closure(heap, h).code;
    let places = closure_places().read().unwrap_or_else(|e| e.into_inner());
    let mut lines = places.get(&code).map(|place| place.lines());
    let library = lines.as_mut().and_then(|l| l.next()).map(str::to_string);
    let function = lines.as_mut().and_then(|l| l.next()).unwrap_or_default();
    let (first, variables, _) = scope_variables(heap, h, from);
    let variable = (variables.iter().position(|v| *v == held))
        .and_then(|k| lines.as_mut().and_then(|l| l.nth(first + k)));
    let place = match variable {
        Some(variable) if !function.is_empty() => format!("field {variable} in {function}"),
        _ => vm_object_text(heap, h),
    };
    (place, library)
}

/// What the way says of `h`, whose body holds `held`, and the library of its class.
fn place_in_object(heap: &Heap, h: i64, held: i64) -> (String, Option<String>) {
    let class = i64::from(heap.class(h));
    let field = FIELD_NAMES.with(|names| {
        let names = names.borrow();
        let k = heap.object(h)?.iter().position(|f| f == (held, true))?;
        let name = names.get(&class)?.split(' ').nth(k)?;
        (name != "-").then(|| name.to_string())
    });
    let text = vm_object_text(heap, h);
    let library = if class < crate::layout::FIRST_FREE_CID
        || class >= i64::from(crate::layout::SHAPE_BASE_ID)
    {
        // A list or a record.
        Some("dart:core".to_string())
    } else {
        CLASS_LIBRARIES.with(|m| m.borrow().get(&class).map(|(uri, _)| uri.clone()))
    };
    (
        match field {
            Some(field) => format!("{field} in {text}"),
            None => text,
        },
        library,
    )
}
