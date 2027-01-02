//! Compilation context of the `dartforge-emit-native` crate.

mod constant_strings;
mod layout_type_identity;
mod shorthands;

use dartforge_elements::model::{FunctionElementId, LibraryId, Program, UnitId};
use dartforge_intern::{Interner, SymbolId};
use dartforge_types::resolve::OutlineTypes;
use dartforge_types::resolved::{BodyTypes, Resolved};
use dartforge_types::table::{CoreTypes, Type, TypeId, TypeTable};

/// Semantic member identity used by immutable dispatch caches.
type DispatchKey = (dartforge_elements::model::ClassId, SymbolId);
/// Shared dispatch implementations, cached once per immutable program.
type Implementations = std::sync::Arc<Vec<crate::lower::sdk_source::Implementation>>;
/// Implementations annotated with their runtime class identifiers.
type ClassImplementations = std::sync::Arc<Vec<(i64, crate::lower::sdk_source::Implementation)>>;

pub struct Context<'a> {
    pub program: &'a Program,
    pub interner: &'a Interner,
    pub table: &'a TypeTable,
    pub core: &'a CoreTypes,
    pub outline: &'a OutlineTypes,
    pub bodies: &'a BodyTypes,
    /// The static member or enum constant that each `.id` reads
    /// (`context/shorthands.rs`).
    shorthand_members:
        std::collections::HashMap<(UnitId, dartforge_frontend::ast::ExprId), Resolved>,
    /// A copy of `table` for the subtype tests of [`Context::inherited_default`],
    /// which intern types; made on the first one.
    subtype_table: std::sync::Mutex<Option<TypeTable>>,
    /// Proven interpolated strings for this module, evaluated once during lowering.
    constant_strings: std::sync::OnceLock<
        std::collections::HashMap<(UnitId, dartforge_frontend::ast::ExprId), Vec<u8>>,
    >,
    /// [`Context::environment`], where the program has none.
    pub(crate) environment:
        std::sync::OnceLock<dartforge_elements::environment::CompilationEnvironment>,
    /// [`Context::environment_name`], by unit.
    environment_names:
        std::sync::RwLock<std::collections::HashMap<UnitId, constant_strings::UnitNames>>,
    /// `JSValue` of `dart:_js_helper` and its members, found once (the
    /// WebAssembly target's JavaScript interop, `lower/js_interop.rs`).
    pub(crate) js_value: std::sync::OnceLock<Option<crate::lower::js_interop::JsHelpers>>,
    /// [`Context::js_annotations`], read on first use.
    pub(crate) js_annotations: std::sync::OnceLock<dartforge_types::js_annotations::Annotations>,
    /// `CodeUnits` of `dart:_internal` (what `String.codeUnits` returns): its
    /// class id and the position of its `_string` field, found once
    /// (`lower/typed_items.rs`, the inline `[]` of an `int` list).
    pub(crate) code_units: std::sync::OnceLock<Option<(u32, usize)>>,
    /// What the names of types mean in the program, computed once (`lower/value_keys.rs`).
    pub(crate) types_hash: std::sync::OnceLock<i64>,
    /// What the constants of the program are made of (`lower/value_keys.rs`).
    pub(crate) constants_hash: std::sync::OnceLock<i64>,
    /// Identity of the SDK marker, never of a same-named user class.
    finalizable_class: Option<dartforge_elements::model::ClassId>,
    pub entry_lib: Option<LibraryId>,
    /// The program's `main`: the top-level function the entry library
    /// exports under that name, declared there or re-exported from another
    /// library (`export 'other.dart';`), as the VM finds it.
    pub entry_main: Option<usize>,
    /// Runtime class id of each program class (P2): the order of the
    /// stable path (`library_name`, class name), starting from 1,
    /// skipping the 1000–1012 range of the runtime error classes. `None` for
    /// the SDK classes.
    pub class_ids: Vec<Option<u32>>,
    /// With the source SDK, the ids of the SDK classes come from this table
    /// (`sdk_module::sdk_class_ids`), the same as the SDK module's: the
    /// program loads only the libraries it imports, and numbering by what it
    /// loaded would give ids different from those of the compiled SDK.
    pub fixed_sdk_ids: Option<std::sync::Arc<IdTable>>,
    /// The record shapes with a named field of the program (P3): number of
    /// positionals and the names, sorted — each one is a record "class"
    /// with id `SHAPE_BASE_ID + index`. Those of the compiled SDK come first, in
    /// the order of its table ([`IdTable::shapes`]): the program and the SDK
    /// module give the same id to the same shape.
    pub record_shapes: Vec<(usize, Vec<String>)>,
    /// How many of `record_shapes` belong to the compiled SDK.
    pub sdk_shapes: usize,
    /// Directory of the entry library: the `file:` libraries are
    /// named by the path relative to it (stable across machines).
    root: Option<std::path::PathBuf>,
    /// This context lowers an SDK library into a separate object.
    pub sdk_library: bool,
    /// Enables certified enum identity comparisons during constant-pattern lowering.
    pub(crate) enum_pattern_identity_enabled: bool,
    /// Produces ownership facts only for the --memory=arc policy.
    pub arc_memory: bool,
    /// ARC whose stores into young objects come out inline
    /// ([`crate::hir::Module::arc_nursery_writes`]).
    pub arc_nursery_writes: bool,
    /// The `assert`s are compiled (`DartFlags::enable_asserts`,
    /// `lower/statements.rs`); off, they emit nothing.
    pub enable_asserts: bool,
    /// `const bool.fromEnvironment("dart.vm.product")` (`DartFlags::product`,
    /// `lower/environment.rs`).
    pub product: bool,
    /// `dart.library.<name>` of the destination's SDK layout: present libraries,
    /// each with its `supported` flag (`sdk_module::library_support`).
    pub library_support: std::collections::HashMap<String, bool>,
    /// The libraries are those of Dart 3.14 or newer, whose SIMD classes changed.
    pub since_3_14: bool,
    /// Production AOT (`--optimize`, or the production profile of the SDK):
    /// the platform constants of the target fold (`lower/platform.rs`).
    /// Development and the JIT read them at run time.
    pub production: bool,
    /// The program of the JIT, whose code may outlive a reload: a function that the
    /// new text removed keeps its old body, and an enum value keeps its identity
    /// but takes the index of the new text.
    pub reloadable: bool,
    /// The program of a session that gets edits, which is reloadable too. Code that
    /// lives through an edit calls the functions that the program has then, so it has no
    /// copy of a function of the program and keeps no fact about one
    /// (`lower::mark_replaceable`), nor about the classes ([`Self::has_strangers`],
    /// `lower/reload_objects.rs`).
    pub open_text: bool,
    /// Per library: the body of its functions is compiled (the program's;
    /// with [`Context::with_source_sdk`], also those of the source SDK).
    pub compiled: Vec<bool>,
    /// Per library: its functions are lowered **in this** module (the
    /// program's; in a source SDK module, only its library). The other
    /// compiled ones live in another object and are called through the symbol.
    pub in_module: Vec<bool>,
    /// P6: the SDK libraries compiled from source with the program
    /// (`source.rs`); their `is_sdk` is already off in the copy of the
    /// `Program`. Empty for those who do not use `dart:async`.
    pub from_source: std::collections::HashSet<LibraryId>,
    /// The classes some class of the program applies as a mixin (`with M`),
    /// directly or through a mixin application: a `mixin`, a `mixin class`
    /// or a pre-3.0 class. Their fields have no fixed position.
    pub mixed_in: std::collections::HashSet<dartforge_elements::model::ClassId>,
    /// RTI: the position of each SDK class (without a heap class id) in the
    /// order of the stable path — the RTI id is `0x2000_0000 +` it
    /// (`lower::rti`, `Context::id_rti`).
    pub sdk_rti_ids: std::collections::HashMap<dartforge_elements::model::ClassId, u32>,
    /// P6: the program uses `dart:async` and has the event loop after
    /// `main` (with the source SDK, `dart:async` is that of the cached module, and
    /// `from_source` stays empty).
    pub uses_dart_async: bool,
    /// A library of the program imports or exports `dart:isolate`: a closure can be in a
    /// message, whose copy reads the scopes of its variables (`layout::scopes_word`). Never in
    /// the module of an SDK library, which serves every program.
    pub sends_messages: bool,
    /// P6: the symbols of the source functions with a body (`lower::with_source_body`).
    pub with_source_body: std::sync::OnceLock<std::collections::HashSet<String>>,
    /// `dart:ffi`: the layout of the structs and unions of the program (`lower::ffi::composites`).
    pub ffi_composites: std::sync::OnceLock<Option<crate::lower::ffi::Composites>>,
    /// The values of the `dart:ffi` annotations of the program's compounds,
    /// ABI-specific integers, native functions and variables
    /// (`dartforge_types::phase_ffi::layout_annotations`). The SDK has none.
    pub ffi_annotations:
        std::collections::HashMap<(UnitId, usize), dartforge_types::phase_ffi::LayoutAnnotation>,
    /// The mixins that some concrete class applies more than once, with the
    /// largest number of applications (`lower::members::applied_more_than_once`).
    pub repeated_mixins:
        std::sync::OnceLock<std::collections::HashMap<dartforge_elements::model::ClassId, usize>>,
    /// The erased extension types (`erasure.rs`), computed before the
    /// context; empty without an extension type.
    pub te: crate::erasure::ExtensionTypes,
    /// J05: with debug information, the start of each line of each
    /// unit (by the index of the unit), for the positions of the instructions.
    /// Also turned on by the symbolic stack trace (§13.14), which uses the positions without
    /// DWARF.
    pub debug_info: Option<Vec<Vec<u32>>>,
    /// J05: the positions become line tables of the debugger (`--debug`);
    /// without this, only the symbolic stack trace uses them.
    pub dwarf: bool,
    /// The symbolic stack trace (§13.14) is on: the lowering marks the functions
    /// (hidden frames, `async` bodies, links of awaiters) and inserts the
    /// stack trace stack.
    pub stack_trace: bool,
    /// JIT reload (J03): the ids the live generation gave to the program
    /// classes, by `(library, class)`. The same class keeps the same
    /// id; a new class gets an id above all of them (the live objects
    /// in the heap keep the id).
    previous_ids: Option<std::collections::HashMap<(String, String), u32>>,
    /// The ids of the program classes that had, in some generation of this
    /// session, a subtype that is not one any more ([`Self::has_strangers`]).
    former_supertypes: std::collections::BTreeSet<u32>,
    /// On a reload, the numbers that the enum values of the earlier generations have.
    pub enum_names: crate::llvm::refresh::EnumNames,
    /// The variables of the live generation, with the types that they had in the session.
    pub previous_variables: Vec<crate::lower::reload_variables::VariableSlot>,
    /// What the type of each variable adds to its path ([`Context::variable_suffix`]).
    variable_suffixes: std::sync::OnceLock<
        std::collections::HashMap<dartforge_elements::model::VariableId, String>,
    >,
    /// The functions of the live generation, with the signatures that they had in the
    /// session, and where those of each path are.
    pub previous_functions: Vec<crate::lower::reload_functions::FunctionEntry>,
    previous_function_places: std::collections::HashMap<String, Vec<usize>>,
    /// On a reload, what `super` found in the objects of the live generation.
    pub previous_super: Vec<crate::lower::reload_super::SuperEntry>,
    /// What the signature of each function adds to its path ([`Context::function_suffix`]).
    function_suffixes: std::sync::OnceLock<std::collections::HashMap<usize, String>>,
    /// The calls of this generation that leave arguments out, by the symbol that they call:
    /// the function and the parameters that get one (`lower/reload_functions.rs`).
    pub(crate) call_shapes:
        std::sync::Mutex<std::collections::BTreeMap<String, (usize, Vec<usize>)>>,
    /// The closed world of the program (`native_world.rs`): a program function or
    /// global outside it becomes a body that throws. `None`: no pruning
    /// (the SDK modules, `DARTFORGE_NO_PROGRAM_PRUNING=1`).
    pub world: Option<dartforge_world::World>,
    /// Memo of `sdk_source::implementations` by (class, name): the lookup
    /// walks ALL the program classes and the linearization of each one, and
    /// is done at each member access by class dispatch. In a real
    /// program (new_sali/backend: thousands of classes, hundreds of thousands
    /// of accesses) it was quadratic and dominated emission (minutes). The
    /// result only depends on the program and the compiled libraries, fixed
    /// after the construction of the context.
    pub implementations_memo:
        std::sync::RwLock<std::collections::HashMap<DispatchKey, Implementations>>,
    /// What the lowering has read of the constants that have a name.
    pub(crate) known_constants: crate::lower::known_constants::KnownConstants,
    /// `Context::void_returns_value`, by function.
    pub void_value_memo: std::sync::RwLock<std::collections::HashMap<usize, bool>>,
    /// `capture::uses_parameters_in_closure`, by method.
    pub(crate) parameters_in_closure_memo: std::sync::RwLock<
        std::collections::HashMap<
            (
                dartforge_elements::model::UnitId,
                dartforge_frontend::ast::FunctionId,
            ),
            bool,
        >,
    >,
    /// The subtypes of each class (`Context::subtypes`), computed on the
    /// first query.
    pub subtypes_memo: std::sync::RwLock<
        std::collections::HashMap<
            dartforge_elements::model::ClassId,
            std::sync::Arc<Vec<dartforge_elements::model::ClassId>>,
        >,
    >,
    /// Likewise for `sdk_source::implementations_by_class`.
    pub implementations_by_class_memo:
        std::sync::RwLock<std::collections::HashMap<DispatchKey, Option<ClassImplementations>>>,
    /// Selected SDK multiplication semantics, certified once for this immutable program.
    pub(crate) primitive_multiply_certificate: std::sync::OnceLock<bool>,
    /// Experimental guarded multiplication; disabled unless explicitly requested.
    pub(crate) primitive_multiply_enabled: bool,
    /// Explicit opt-in; selected source and immutable registration are separate proofs.
    pub(crate) primitive_clamp_enabled: bool,
}

/// The name of the variable of a `:x`/`:var x`/`:x?`/`:x as T` pattern.
pub fn pattern_variable_name(
    ast: &dartforge_frontend::ast::Ast,
    mut p: dartforge_frontend::ast::PatternId,
) -> Option<SymbolId> {
    use dartforge_frontend::ast::PatternKind;
    loop {
        match &ast.pattern(p).kind {
            PatternKind::Variable { name, .. } => return Some(name.sym),
            PatternKind::NullCheck(x)
            | PatternKind::NullAssert(x)
            | PatternKind::Cast { pattern: x, .. } => p = *x,
            _ => return None,
        }
    }
}

/// First class id of the record shapes with a named field (well above
/// the ids of the program classes).
pub const SHAPE_BASE_ID: u32 = dartforge_runtime::layout::SHAPE_BASE_ID;

/// Escapes a part of a stable symbol: letters, digits and `_` stay; the
/// rest becomes `$` and two hexadecimal digits per UTF-8 byte. The `.` separates the
/// parts, so it never appears raw inside one — the symbol is injective.
pub fn escape_str(part: &str) -> String {
    let mut s = String::with_capacity(part.len());
    for b in part.bytes() {
        if b.is_ascii_alphanumeric() || b == b'_' {
            s.push(b as char);
        } else {
            s.push_str(&format!("${b:02x}"));
        }
    }
    s
}

/// The name of the library whose file is `path`, relative to the directory of
/// the program: the path, with `/` on any system. A `\` is part of a file's
/// name outside Windows, and stays.
///
/// Two forms get a `./`, which no relative path has of its own, so that two
/// files never share a name and no file is taken for something else:
///
/// * only letters, digits and `_` (`import 'rti';`), which [`escape_str`] does
///   not change: the symbols of the library would look like one of the
///   compiler's own families (`df.rti.`, `df.mt.`, `df.specialized.`);
/// * a `:` (`import 'dart%3Ax.dart';`), which only the name of a `dart:` or
///   `package:` library has.
fn relative_library_name(path: &str) -> String {
    let name = if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.to_string()
    };
    let plain = name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if plain || name.contains(':') {
        format!("./{name}")
    } else {
        name
    }
}

impl<'a> Context<'a> {
    /// Program function `f` was left outside the closed world (it becomes a body that
    /// throws). Only functions of program libraries, with a function node
    /// (methods, top-level, accessors); never constructors.
    pub fn pruned_function(&self, f: usize) -> bool {
        let Some(m) = &self.world else { return false };
        let func = &self.program.functions[f];
        !self.program.library(func.library).is_sdk
            && matches!(
                func.node,
                dartforge_elements::model::FunctionRef::Function { .. }
            )
            && !m.is_live_function(dartforge_elements::model::FunctionElementId(f as u32))
    }

    /// Instance field `v` of a program class was left outside the
    /// closed world (nobody reads or writes it).
    pub fn pruned_field(&self, v: dartforge_elements::model::VariableId) -> bool {
        let Some(m) = &self.world else { return false };
        let var = &self.program.variables[v.0 as usize];
        if self.program.library(var.library).is_sdk {
            return false;
        }
        // The world follows the implicit accessors of the field (instance
        // members with `variable`), not the variable.
        let Some(c) = var.class else { return false };
        let mut accessors = self.program.classes[c.0 as usize]
            .instance_members
            .values()
            .filter(|f| self.program.functions[f.0 as usize].variable == Some(v))
            .peekable();
        accessors.peek().is_some() && accessors.all(|f| !m.is_live_function(*f))
    }

    /// Instance member `f` of a program class (a method, an explicit or implicit
    /// field accessor) was left outside the closed world: no
    /// entry in the method table nor adapter.
    pub fn pruned_member(&self, f: usize) -> bool {
        let Some(m) = &self.world else { return false };
        let func = &self.program.functions[f];
        // Only what has a written body (`FunctionRef::Function`) or is a field
        // accessor: the synthetic members (the `noSuchMethod` forwarders
        // that the CFE would create) do not go through the world, and without an
        // entry in the table the call fell into `NoSuchMethodError`
        // (corpus/js/223_nosuchmethod_argumentos).
        let with_node = matches!(
            func.node,
            dartforge_elements::model::FunctionRef::Function { .. }
        ) || func.variable.is_some();
        with_node
            && !self.program.library(func.library).is_sdk
            && !matches!(
                func.kind,
                dartforge_elements::model::FunctionKind::Constructor
                    | dartforge_elements::model::FunctionKind::SyntheticConstructor
            )
            && !m.is_live_function(dartforge_elements::model::FunctionElementId(f as u32))
    }

    /// Program global `v` was left outside the closed world.
    pub fn pruned_global(&self, v: dartforge_elements::model::VariableId) -> bool {
        let Some(m) = &self.world else { return false };
        let var = &self.program.variables[v.0 as usize];
        // A `const` always stays: the getter is small.
        !var.const_ && !self.program.library(var.library).is_sdk && !m.is_live_variable(v)
    }

    /// The program classes that are subtypes of `cid` (itself included), in
    /// element id order — what the implementation lookups used to
    /// walk by scanning ALL the classes at each member access. Of the extension
    /// types only `cid`: no object has one as its class, so `extension type
    /// Id(int i) implements int` does not open `int`.
    pub fn subtypes(
        &self,
        cid: dartforge_elements::model::ClassId,
    ) -> std::sync::Arc<Vec<dartforge_elements::model::ClassId>> {
        if let Some(r) = self
            .subtypes_memo
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&cid)
        {
            return r.clone();
        }
        let r: std::sync::Arc<Vec<_>> = std::sync::Arc::new(
            (0..self.program.classes.len() as u32)
                .map(dartforge_elements::model::ClassId)
                .filter(|&k| {
                    crate::lower::members::subclass_of(self, k, cid)
                        && (k == cid || !self.is_extension_type(k))
                })
                .collect(),
        );
        self.subtypes_memo
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(cid, r.clone());
        r
    }

    /// Turns debug information on (J05): indexes the lines of the units.
    pub fn link_debug(&mut self) {
        let lines = self
            .program
            .units
            .iter()
            .map(|u| {
                std::iter::once(0)
                    .chain(
                        u.source
                            .bytes()
                            .enumerate()
                            .filter(|&(_, b)| b == b'\n')
                            .map(|(i, _)| i as u32 + 1),
                    )
                    .collect()
            })
            .collect();
        self.debug_info = Some(lines);
    }

    /// The url of the script of the unit in the VM stack trace (docs/NATIVO-MAPAS-DE-PILHA-E-EXCECOES.md
    /// §13.14): that of the unit (`file:///…`, `package:x/y.dart`); in the SDK, that of the
    /// library for the unit that defines it (`dart:core`) and
    /// `dart:<library>/<file>` for the parts (`dart:core/list.dart`),
    /// with `-patch` for those of the VM and of the native overlay
    /// (`dart:core-patch/growable_array.dart`).
    pub fn stack_trace_url(&self, unit: dartforge_elements::model::UnitId) -> String {
        let u = self.program.unit(unit);
        let library = &self.program.library(u.library).uri;
        let Some(name) = library.strip_prefix("dart:") else {
            return u.uri.clone();
        };
        if u.uri == *library {
            return library.clone();
        }
        let file = u
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| u.uri.rsplit('/').next().unwrap_or_default().to_string());
        let patch = u.path.as_ref().is_some_and(|p| {
            p.components()
                .any(|c| matches!(c.as_os_str().to_str(), Some("_internal" | "native_sdk")))
        });
        if patch {
            format!("dart:{name}-patch/{file}")
        } else {
            format!("dart:{name}/{file}")
        }
    }

    /// `(line, column)`, starting from 1, of byte `offset` of unit `unit`,
    /// with debug info on.
    pub fn line_and_column(
        &self,
        unit: dartforge_elements::model::UnitId,
        offset: usize,
    ) -> Option<(u32, u32)> {
        let starts = self.debug_info.as_ref()?.get(unit.0 as usize)?;
        let offset = u32::try_from(offset).ok()?;
        let line = starts.partition_point(|&i| i <= offset);
        let start = starts[line.checked_sub(1)?];
        Some((line as u32, offset - start + 1))
    }

    pub fn new(
        program: &'a Program,
        interner: &'a Interner,
        table: &'a TypeTable,
        core: &'a CoreTypes,
        outline: &'a OutlineTypes,
        bodies: &'a BodyTypes,
    ) -> Self {
        let root = program.entry.and_then(|l| {
            let u = *program.library(l).units.first()?;
            program
                .unit(u)
                .path
                .as_ref()?
                .parent()
                .map(|p| p.to_path_buf())
        });
        let mut ctx = Self {
            program,
            interner,
            table,
            core,
            outline,
            bodies,
            shorthand_members: shorthands::members(program, bodies),
            subtype_table: std::sync::Mutex::new(None),
            constant_strings: std::sync::OnceLock::new(),
            environment: std::sync::OnceLock::new(),
            environment_names: Default::default(),
            js_value: std::sync::OnceLock::new(),
            js_annotations: std::sync::OnceLock::new(),
            code_units: std::sync::OnceLock::new(),
            types_hash: std::sync::OnceLock::new(),
            constants_hash: std::sync::OnceLock::new(),
            finalizable_class: program.classes.iter().enumerate().find_map(|(i, c)| {
                (program.library(c.library).uri == "dart:ffi"
                    && interner.resolve(c.name) == "Finalizable")
                    .then_some(dartforge_elements::model::ClassId(i as u32))
            }),
            entry_lib: program.entry,
            mixed_in: mixed_in_classes(program),
            entry_main: entry_main(program, interner),
            class_ids: Vec::new(),
            fixed_sdk_ids: None,
            record_shapes: Vec::new(),
            sdk_shapes: 0,
            root,
            sdk_library: false,
            enum_pattern_identity_enabled: std::env::var("DARTFORGE_NO_ENUM_PATTERN_IDENTITY")
                .as_deref()
                != Ok("1"),
            arc_memory: false,
            arc_nursery_writes: false,
            enable_asserts: true,
            product: false,
            library_support: std::collections::HashMap::new(),
            since_3_14: false,
            production: false,
            reloadable: false,
            open_text: false,
            compiled: program.libraries.iter().map(|l| !l.is_sdk).collect(),
            in_module: program.libraries.iter().map(|l| !l.is_sdk).collect(),
            from_source: std::collections::HashSet::new(),
            sdk_rti_ids: std::collections::HashMap::new(),
            uses_dart_async: false,
            sends_messages: program.libraries.iter().filter(|l| !l.is_sdk).any(|l| {
                let imports = l.imports.iter().map(|i| i.library);
                let exports = l.exports.iter().map(|e| e.library);
                imports
                    .chain(exports)
                    .any(|id| program.library(id).uri == "dart:isolate")
            }),
            with_source_body: std::sync::OnceLock::new(),
            ffi_composites: std::sync::OnceLock::new(),
            ffi_annotations: Default::default(),
            repeated_mixins: std::sync::OnceLock::new(),
            implementations_memo: Default::default(),
            known_constants: Default::default(),
            void_value_memo: Default::default(),
            parameters_in_closure_memo: Default::default(),
            world: None,
            subtypes_memo: Default::default(),
            implementations_by_class_memo: Default::default(),
            primitive_multiply_certificate: Default::default(),
            // Certified against the reviewed SDK sources (`lower/primitive_multiply.rs`,
            // `lower/primitive_clamp.rs`): on by default, `=0` turns each off.
            primitive_multiply_enabled: std::env::var("DARTFORGE_PRIMITIVE_MULTIPLY").as_deref()
                != Ok("0"),
            primitive_clamp_enabled: std::env::var("DARTFORGE_PRIMITIVE_CLAMP").as_deref()
                != Ok("0"),
            te: crate::erasure::ExtensionTypes::default(),
            previous_ids: None,
            former_supertypes: Default::default(),
            enum_names: Default::default(),
            previous_variables: Vec::new(),
            variable_suffixes: std::sync::OnceLock::new(),
            previous_functions: Vec::new(),
            call_shapes: Default::default(),
            previous_super: Vec::new(),
            previous_function_places: std::collections::HashMap::new(),
            function_suffixes: std::sync::OnceLock::new(),
            debug_info: None,
            dwarf: false,
            stack_trace: false,
        };
        ctx.record_shapes = record_shapes_of(program, interner, |_| true)
            .into_iter()
            .collect();
        ctx.number_classes();
        ctx
    }

    /// Turns on the source SDK (P5c): the libraries of the destination's
    /// `source_libraries` get a compiled body and classes with ids.
    pub fn with_source_sdk(mut self) -> Self {
        let sources = crate::sdk_module::source_libraries_of(self.program);
        for (i, l) in self.program.libraries.iter().enumerate() {
            if let Some(name) = l.uri.strip_prefix("dart:")
                && sources.contains(&name)
            {
                self.compiled[i] = true;
            }
        }
        self.number_classes();
        self
    }

    /// [`Context::with_source_sdk`] with the ids of the SDK classes fixed
    /// by the table of the compiled SDK.
    pub fn with_source_sdk_and_ids(mut self, ids: std::sync::Arc<IdTable>) -> Self {
        self.fixed_sdk_ids = Some(ids);
        self.with_source_sdk()
    }

    /// The module of a source SDK library (P5c): only it is lowered
    /// here; the program and the other libraries stay out.
    pub fn only_the_library(mut self, lib: LibraryId) -> Self {
        self.sdk_library = true;
        self.sends_messages = false;
        self.in_module = vec![false; self.program.libraries.len()];
        self.in_module[lib.0 as usize] = true;
        self
    }

    /// JIT reload (J03): numbers the program classes keeping the ids
    /// of the live generation (`ids`, from [`ir_ids`]), and the record shapes
    /// keeping its positions (`shapes`, from [`ir_shapes`]).
    pub fn with_previous_ids(
        mut self,
        ids: std::collections::HashMap<(String, String), u32>,
        shapes: Vec<(usize, Vec<String>)>,
    ) -> Self {
        self.previous_ids = Some(ids);
        self.number_classes();
        // The new shapes come after the live ones; one that vanished from the
        // program stays, because a record of it may be alive.
        let mut own = self.record_shapes.split_off(self.sdk_shapes);
        self.record_shapes.extend(shapes);
        own.retain(|shape| !self.record_shapes.contains(shape));
        self.record_shapes.append(&mut own);
        self
    }

    /// With the subtyping edges `(child, parent)` of the live generation and the
    /// classes it already had in [`Self::program_former_supertypes`]: the classes of
    /// this one that a live object may have as its type without being, in this
    /// program, of a subtype of them. To call after [`Self::with_previous_ids`].
    pub fn with_previous_edges(mut self, edges: &[(u32, u32)], former: &[u32]) -> Self {
        use std::collections::{BTreeMap, BTreeSet, HashMap};
        let mut parents: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for &(child, parent) in edges {
            parents.entry(child).or_default().push(parent);
        }
        let present: HashMap<u32, dartforge_elements::model::ClassId> = (0..)
            .map(dartforge_elements::model::ClassId)
            .zip(&self.class_ids)
            .filter_map(|(class, id)| Some(((*id)?, class)))
            .collect();
        let of_sdk = |c: dartforge_elements::model::ClassId| {
            self.program.library(self.program.class(c).library).is_sdk
        };
        let mut found: BTreeSet<u32> = former.iter().copied().collect();
        for &child in parents.keys() {
            let mut above = BTreeSet::new();
            let mut pending = vec![child];
            while let Some(c) = pending.pop() {
                for &p in parents.get(&c).into_iter().flatten() {
                    if above.insert(p) {
                        pending.push(p);
                    }
                }
            }
            for parent in above {
                let still = match (present.get(&child), present.get(&parent)) {
                    (_, Some(&p)) if of_sdk(p) => true,
                    (Some(&c), Some(&p)) => crate::lower::members::subclass_of(&self, c, p),
                    // `Object` has no id of its own (0).
                    _ => parent == 0,
                };
                if !still {
                    found.insert(parent);
                }
            }
        }
        // What is of a class is of its supertypes, also of those it gained since.
        let seen: Vec<_> = found.iter().filter_map(|id| present.get(id)).collect();
        let mut above = Vec::new();
        for &class in seen {
            let data = self.outline.hierarchy.get(class);
            above.extend(
                data.into_iter()
                    .flat_map(|d| d.supertypes.keys())
                    .filter(|&&c| !of_sdk(c))
                    .filter_map(|c| self.class_ids.get(c.0 as usize).copied().flatten()),
            );
        }
        found.extend(above);
        self.former_supertypes = found;
        self
    }

    /// A live object may have the program class `cid` as its type and be of no subtype
    /// of it that this program knows: its class left the program in a reload, or is not
    /// a subtype of `cid` any more. Such a class is not closed: what an object of it
    /// runs is in the method table of the object.
    ///
    /// In a session that gets edits no class of the program is closed: the next text may
    /// give it a subclass, or another member to a subclass that it has, and the code of
    /// this one goes on running.
    pub fn has_strangers(&self, cid: dartforge_elements::model::ClassId) -> bool {
        if self.open_text
            && !self.program.library(self.program.class(cid).library).is_sdk
            && !self.is_extension_type(cid)
        {
            return true;
        }
        !self.former_supertypes.is_empty()
            && self
                .class_id_of(cid)
                .is_some_and(|id| self.former_supertypes.contains(&id))
    }

    /// Some class of the session has strangers ([`Self::has_strangers`]).
    pub fn any_strangers(&self) -> bool {
        self.open_text || !self.former_supertypes.is_empty()
    }

    /// The program classes whose `(library, class)` has in `ids` one of the ids `made`.
    /// Before the numbering of the classes ([`Self::with_previous_ids`]).
    pub fn classes_with_ids(
        &self,
        ids: &std::collections::HashMap<(String, String), u32>,
        made: &[u32],
    ) -> Vec<dartforge_elements::model::ClassId> {
        let made: std::collections::HashSet<u32> = made.iter().copied().collect();
        (0..self.program.classes.len() as u32)
            .map(dartforge_elements::model::ClassId)
            .filter(|&c| {
                let class = self.program.class(c);
                let key = || {
                    (
                        self.library_name(class.library),
                        self.interner.resolve(class.name).to_string(),
                    )
                };
                !self.program.library(class.library).is_sdk
                    && !class.modifiers.abstract_
                    && !crate::lower::members::is_mixin(self, c)
                    && !self.is_extension_type(c)
                    && ids.get(&key()).is_some_and(|id| made.contains(id))
            })
            .collect()
    }

    /// The ids of the program classes that an object of this session may have: those
    /// that this program creates, and `previous`, those of the earlier generations.
    pub fn made_classes(&self, previous: Vec<u32>) -> Vec<u32> {
        let mut made: std::collections::BTreeSet<u32> = previous.into_iter().collect();
        made.extend(
            (0..self.program.classes.len() as u32)
                .map(dartforge_elements::model::ClassId)
                .filter(|&c| {
                    !self.program.library(self.program.class(c).library).is_sdk
                        && self.world.as_ref().is_none_or(|w| {
                            w.class_level(c) == dartforge_world::ClassLevel::Instantiated
                        })
                })
                .filter_map(|c| self.class_id_of(c)),
        );
        made.into_iter().collect()
    }

    /// The ids of the classes with strangers, also of those that are not in this
    /// program and may come back (`hir::Module::former_supertypes`).
    pub fn program_former_supertypes(&self) -> Vec<u32> {
        self.former_supertypes.iter().copied().collect()
    }

    /// On a reload, the numbers of the enum values of the earlier generations.
    pub fn with_enum_names(mut self, names: crate::llvm::refresh::EnumNames) -> Self {
        self.enum_names = names;
        self
    }

    /// On a reload, the variables of the live generation.
    pub fn with_previous_variables(
        mut self,
        variables: Vec<crate::lower::reload_variables::VariableSlot>,
    ) -> Self {
        self.previous_variables = variables;
        self
    }

    /// What the type of the variable `id` of the program adds to its path, in reloadable
    /// code (`lower/reload_variables.rs`).
    pub(crate) fn variable_suffix(
        &self,
        id: dartforge_elements::model::VariableId,
    ) -> Option<&str> {
        if !self.reloadable {
            return None;
        }
        (self.variable_suffixes)
            .get_or_init(|| crate::lower::reload_variables::suffixes(self))
            .get(&id)
            .map(String::as_str)
    }

    /// On a reload, the functions of the live generation.
    pub fn with_previous_functions(
        mut self,
        functions: Vec<crate::lower::reload_functions::FunctionEntry>,
    ) -> Self {
        for (i, f) in functions.iter().enumerate() {
            (self.previous_function_places)
                .entry(f.path().to_string())
                .or_default()
                .push(i);
        }
        self.previous_functions = functions;
        self
    }

    /// On a reload, what `super` found in the objects of the live generation.
    pub fn with_previous_super(
        mut self,
        entries: Vec<crate::lower::reload_super::SuperEntry>,
    ) -> Self {
        self.previous_super = entries;
        self
    }

    /// The signatures that the function of this path had in the session.
    pub(crate) fn previous_functions_of(
        &self,
        path: &str,
    ) -> impl Iterator<Item = &crate::lower::reload_functions::FunctionEntry> {
        let places = self.previous_function_places.get(path);
        (places.into_iter().flatten()).map(|&i| &self.previous_functions[i])
    }

    /// What the signature of the function `fid` of the program adds to its path, in a
    /// session that gets edits (`lower/reload_functions.rs`).
    pub(crate) fn function_suffix(&self, fid: usize) -> Option<&str> {
        if !self.open_text || self.previous_functions.is_empty() {
            return None;
        }
        (self.function_suffixes)
            .get_or_init(|| crate::lower::reload_functions::suffixes(self))
            .get(&fid)
            .map(String::as_str)
    }

    /// The program has an enum of class id `id`.
    pub fn is_enum_id(&self, id: u32) -> bool {
        let class = |i| dartforge_elements::model::ClassId(i as u32);
        (self.program.classes.iter().enumerate()).any(|(i, c)| {
            c.kind == dartforge_elements::model::ClassKind::Enum
                && self.class_id_of(class(i)) == Some(id)
        })
    }

    /// The ids of the program classes, `(id, library, class)`. On a
    /// reload, also those of the live generation whose class is not in this one (J03):
    /// an object of it may be alive, and the class may come back — the id stays
    /// reserved for it from generation to generation.
    pub fn program_ids(&self) -> Vec<(u32, String, String)> {
        let mut ids: Vec<(u32, String, String)> = self
            .program
            .classes
            .iter()
            .enumerate()
            .filter(|(_, c)| !self.program.library(c.library).is_sdk)
            .filter_map(|(i, c)| {
                let id = self.class_ids.get(i).copied().flatten()?;
                Some((
                    id,
                    self.library_name(c.library),
                    self.interner.resolve(c.name).to_string(),
                ))
            })
            .collect();
        if let Some(previous_ones) = &self.previous_ids {
            let present_set: std::collections::HashSet<(String, String)> =
                ids.iter().map(|(_, l, c)| (l.clone(), c.clone())).collect();
            let mut reserved: Vec<(u32, String, String)> = previous_ones
                .iter()
                .filter(|(key, _)| !present_set.contains(*key))
                .map(|((l, c), id)| (*id, l.clone(), c.clone()))
                .collect();
            reserved.sort();
            ids.extend(reserved);
        }
        ids
    }

    /// The layout of the objects of each program class (J03, see
    /// `hir::Module::program_fields`).
    pub fn program_fields(&self) -> Vec<(u32, usize, Vec<crate::hir::LayoutField>)> {
        (0..self.program.classes.len() as u32)
            .map(dartforge_elements::model::ClassId)
            .filter(|&c| !self.program.library(self.program.class(c).library).is_sdk)
            .filter_map(|c| {
                let id = self.class_id_of(c)?;
                let fields = crate::lower::members::layout(self, c)
                    .into_iter()
                    .map(|v| {
                        let var = &self.program.variables[v.0 as usize];
                        let t = crate::lower::members::variable_type(self, v);
                        let nullable =
                            matches!(self.table.get(t), Type::Dynamic | Type::Void | Type::Null)
                                || self.table.get(t).is_declared_nullable();
                        crate::hir::LayoutField {
                            name: self.symbol_name(var.name).to_string(),
                            owner: var.class.map(|class| {
                                format!(
                                    "{}:{}",
                                    escape_str(&self.library_name(var.library)),
                                    escape_str(self.symbol_name(self.program.class(class).name))
                                )
                            }),
                            nullable,
                            late: var.late,
                            ty: self.table.format(t, self.interner, self.program),
                            type_identity: self.layout_type_identity(t),
                        }
                    })
                    .collect();
                Some((id, crate::lower::enums::layout_base(self, c), fields))
            })
            .collect()
    }

    /// The parameter whose default the `super.x` parameter `i` of the constructor
    /// `f`, without one of its own, inherits
    /// ([`dartforge_types::super_parameters`]).
    pub fn inherited_default(
        &self,
        f: FunctionElementId,
        i: usize,
    ) -> Option<(FunctionElementId, usize)> {
        use dartforge_types::super_parameters;
        // Most have none anywhere (`super.key`): no copy of the table for them.
        super_parameters::written_default(self.program, self.interner, f, i)?;
        let mut table =
            (self.subtype_table.lock()).unwrap_or_else(std::sync::PoisonError::into_inner);
        super_parameters::inherited_default(
            self.program,
            self.interner,
            table.get_or_insert_with(|| self.table.clone()),
            Some(self.core),
            self.outline,
            Some(self.bodies),
            f,
            i,
        )
    }

    /// Is the body of the functions of the library compiled?
    pub fn compiled_library(&self, lib: LibraryId) -> bool {
        self.compiled[lib.0 as usize]
    }

    /// Are the functions of the library lowered in this module?
    pub fn library_in_module(&self, lib: LibraryId) -> bool {
        self.in_module[lib.0 as usize]
    }

    /// Whether `name`, written in library `from`, names a member that library
    /// `owner` declares: a private name belongs to one library, and another
    /// library's `_x` is a different member.
    pub fn names_member_of(&self, name: SymbolId, from: LibraryId, owner: LibraryId) -> bool {
        from == owner || !self.symbol_name(name).starts_with('_')
    }

    /// The instance member `name` that class `c` declares, for a name written
    /// in library `from` ([`Self::names_member_of`]).
    pub fn declared_for(
        &self,
        c: dartforge_elements::model::ClassId,
        name: SymbolId,
        from: LibraryId,
    ) -> Option<dartforge_elements::model::FunctionElementId> {
        let f = *self.program.class(c).instance_members.get(&name)?;
        self.names_member_of(name, from, self.program.functions[f.0 as usize].library)
            .then_some(f)
    }

    /// The instance field `name` that class `c` declares, for a name written in
    /// library `from`.
    pub fn field_for(
        &self,
        c: dartforge_elements::model::ClassId,
        name: SymbolId,
        from: LibraryId,
    ) -> Option<dartforge_elements::model::VariableId> {
        self.program.class(c).fields.iter().copied().find(|&v| {
            let var = self.program.variable(v);
            !var.static_ && var.name == name && self.names_member_of(name, from, var.library)
        })
    }

    /// Class `name` of `dart:<lib>` (source SDK), if loaded.
    pub fn sdk_class(&self, lib: &str, name: &str) -> Option<dartforge_elements::model::ClassId> {
        let uri = format!("dart:{lib}");
        let sym = self.interner.lookup(name)?;
        self.program
            .classes
            .iter()
            .position(|c| c.name == sym && self.program.library(c.library).uri == uri)
            .map(|i| dartforge_elements::model::ClassId(i as u32))
    }

    /// Stable class ids (P2): the compiled classes in path order — the SDK
    /// ones first (group 0), in a range that only depends on the
    /// SDK, then the program ones —, starting at 128, skipping 1000–1012; the
    /// classes of `layout::cid::FROM_SDK` have a fixed cid (1–65). With the table
    /// of the SDK (`fixed_sdk_ids`), the SDK ones come from it and the program ones
    /// start after the largest.
    fn number_classes(&mut self) {
        let program = self.program;
        let mut ids = vec![None; program.classes.len()];
        let mut keys: Vec<(String, String, usize)> = Vec::new();
        // 1–127 belong to the fixed cids (docs/NATIVO-ESPACO-UNIFICADO.md §2.4).
        let mut next = dartforge_runtime::layout::FIRST_FREE_CID as u32;
        match self.fixed_sdk_ids.clone() {
            Some(table) => {
                for (i, c) in program.classes.iter().enumerate() {
                    if !self.compiled[c.library.0 as usize] {
                        continue;
                    }
                    let lib = self.library_name(c.library);
                    let name = self.interner.resolve(c.name).to_string();
                    if program.library(c.library).is_sdk {
                        let id = table.ids.get(&(lib, name)).copied().unwrap_or_else(|| {
                            panic!(
                                "class {}::{} without an id in the table of the compiled SDK (stale cache)",
                                self.library_name(c.library),
                                self.interner.resolve(c.name)
                            )
                        });
                        ids[i] = Some(id);
                    } else if c.kind != dartforge_elements::model::ClassKind::ExtensionType {
                        // An extension type has no object in the heap: the
                        // value is that of the representation.
                        keys.push((lib, name, i));
                    }
                }
                next = table.next_item;
                self.shapes_of_the_sdk_first(&table.shapes);
            }
            None => {
                let sdk = sdk_class_ids(program, self.interner, &self.compiled);
                for (i, c) in program.classes.iter().enumerate() {
                    if !self.compiled[c.library.0 as usize] {
                        continue;
                    }
                    if program.library(c.library).is_sdk {
                        ids[i] = sdk
                            .ids
                            .get(&(
                                self.library_name(c.library),
                                self.interner.resolve(c.name).to_string(),
                            ))
                            .copied();
                    } else if c.kind != dartforge_elements::model::ClassKind::ExtensionType {
                        keys.push((
                            self.library_name(c.library),
                            self.interner.resolve(c.name).to_string(),
                            i,
                        ));
                    }
                }
                next = next.max(sdk.next_item);
                self.shapes_of_the_sdk_first(&sdk.shapes);
            }
        }
        keys.sort();
        // Reload (J03): a class the live generation already numbered keeps its
        // id; the new ones come after the largest (never that of one that vanished:
        // an object of it may be alive).
        if let Some(previous_ones) = &self.previous_ids {
            if let Some(&larger) = previous_ones.values().max() {
                next = next.max(larger + 1);
            }
            keys.retain(
                |(lib, name, i)| match previous_ones.get(&(lib.clone(), name.clone())) {
                    Some(&id) => {
                        ids[*i] = Some(id);
                        false
                    }
                    None => true,
                },
            );
        }
        for (_, _, i) in keys {
            if (1000..=1012).contains(&next) {
                next = 1013;
            }
            ids[i] = Some(next);
            next += 1;
        }
        self.class_ids = ids;
        // RTI: the SDK classes without a heap id (the uncompiled ones), in
        // the order of the stable path.
        let mut sdk: Vec<(String, String, usize)> = program
            .classes
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                program.library(c.library).is_sdk && !self.compiled[c.library.0 as usize]
            })
            .map(|(i, c)| {
                (
                    self.library_name(c.library),
                    self.interner.resolve(c.name).to_string(),
                    i,
                )
            })
            .collect();
        sdk.sort();
        self.sdk_rti_ids = sdk
            .into_iter()
            .enumerate()
            .map(|(k, (_, _, i))| (dartforge_elements::model::ClassId(i as u32), k as u32))
            .collect();
    }

    /// The name `name` written in the library `lib`, as a `Symbol` carries it: a
    /// private one belongs to its library, and goes with a hexadecimal mark after an
    /// `@`, like the VM's mangled name (`Symbol.computeUnmangledName` takes it away).
    /// The runtime builds the same text from a selector (`selectors.rs`,
    /// `symbol_name`).
    pub fn symbol_text(&self, name: &str, lib: LibraryId) -> String {
        if !name.starts_with('_') {
            return name.to_string();
        }
        let library = crate::lower::closures::hash_name(&self.library_name(lib));
        format!("{name}@{:016x}", library as u64)
    }

    /// The stable name of a library (P2): `dart:x` and `package:a/b.dart`
    /// as they are; `file:` by the path relative to the directory of the entry
    /// library, with `/` (the same program has the same symbols on
    /// any machine and checkout; see [`relative_library_name`]). A file outside
    /// that directory, or whose path is not UTF-8, keeps its URI.
    pub fn library_name(&self, lib: LibraryId) -> String {
        let l = self.program.library(lib);
        if !l.uri.starts_with("file:") {
            return l.uri.clone();
        }
        let path = l
            .units
            .first()
            .and_then(|u| self.program.unit(*u).path.clone());
        if let (Some(c), Some(r)) = (path, self.root.as_ref())
            && let Ok(rel) = c.strip_prefix(r)
            && let Some(rel) = rel.to_str()
        {
            return relative_library_name(rel);
        }
        l.uri.clone()
    }

    /// Puts the shapes of the compiled SDK at the start of `record_shapes`.
    fn shapes_of_the_sdk_first(&mut self, sdk: &[(usize, Vec<String>)]) {
        if sdk.is_empty() {
            return;
        }
        self.record_shapes.retain(|shape| !sdk.contains(shape));
        self.record_shapes.splice(0..0, sdk.iter().cloned());
        self.sdk_shapes = sdk.len();
    }

    /// The positions in `record_shapes` of the shapes that this module defines
    /// (class, method table, `toString`, `==` and `hashCode`): in the compiled
    /// SDK, the module of `dart:core` has all of its own; the program has the
    /// ones that the SDK lacks.
    pub fn defined_shapes(&self) -> std::ops::Range<usize> {
        if !self.sdk_library {
            self.sdk_shapes..self.record_shapes.len()
        } else if self
            .library_of("dart:core")
            .is_some_and(|core| self.library_in_module(core))
        {
            0..self.sdk_shapes
        } else {
            0..0
        }
    }

    /// The unit where the functions of the shapes are lowered.
    pub fn shape_unit(&self) -> Option<UnitId> {
        let library = if self.sdk_library {
            self.library_of("dart:core")
        } else {
            self.entry_lib
        };
        self.program.library(library?).units.first().copied()
    }

    fn library_of(&self, uri: &str) -> Option<LibraryId> {
        let at = self.program.libraries.iter().position(|l| l.uri == uri)?;
        Some(LibraryId(at as u32))
    }

    /// Class id of the record shape `(npos, names)`, if the program has it.
    pub fn shape_id(&self, npos: usize, names: &[String]) -> Option<u32> {
        self.record_shapes
            .iter()
            .position(|(p, n)| *p == npos && n.as_slice() == names)
            .map(|i| SHAPE_BASE_ID + i as u32)
    }

    /// Runtime class id of a program class.
    pub fn class_id_of(&self, cid: dartforge_elements::model::ClassId) -> Option<u32> {
        self.class_ids.get(cid.0 as usize).copied().flatten()
    }

    pub fn symbol_name(&self, sym: SymbolId) -> &str {
        self.interner.resolve(sym)
    }

    /// The static type of `expr`, **erased** (`erasure.rs`): it is the type
    /// the value has at run time, which decides representation,
    /// fast paths and type tests.
    pub fn get_type(&self, unit: UnitId, expr: dartforge_frontend::ast::ExprId) -> Option<TypeId> {
        self.get_type_raw(unit, expr).map(|t| self.te.erase(t))
    }

    /// The static type of `expr` as inference gave it, with extension
    /// types: only the route of their members and the type arguments of those
    /// members use it.
    pub fn get_type_raw(
        &self,
        unit: UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> Option<TypeId> {
        let u_idx = unit.0 as usize;
        if u_idx < self.bodies.units.len() {
            self.bodies.units[u_idx].get_type(expr)
        } else {
            None
        }
    }

    /// The erased type of `t` (see [`Context::get_type`]).
    pub fn erase(&self, t: TypeId) -> TypeId {
        self.te.erase(t)
    }

    /// `c` is an extension type (erased at run time).
    pub fn is_extension_type(&self, c: dartforge_elements::model::ClassId) -> bool {
        self.program.classes[c.0 as usize].kind
            == dartforge_elements::model::ClassKind::ExtensionType
    }

    /// What `expr` denotes. A dot shorthand of a static member or enum constant
    /// denotes that member, like `D.id`; one of a constructor, the class.
    pub fn get_resolved(
        &self,
        unit: UnitId,
        expr: dartforge_frontend::ast::ExprId,
    ) -> Option<&Resolved> {
        if !self.shorthand_members.is_empty()
            && let Some(member) = self.shorthand_members.get(&(unit, expr))
        {
            return Some(member);
        }
        let u_idx = unit.0 as usize;
        if u_idx < self.bodies.units.len() {
            self.bodies.units[u_idx].get_resolved(expr)
        } else {
            None
        }
    }

    /// `int` or `int?` of `dart:core`.
    pub fn is_int(&self, ty: TypeId) -> bool {
        self.is_of_class(ty, self.core.int_class)
    }

    /// `String` or `String?` of `dart:core`.
    pub fn is_string(&self, ty: TypeId) -> bool {
        self.is_of_class(ty, self.core.string_class)
    }

    /// By the class and not by its name: a program may declare its own `String`.
    fn is_of_class(&self, ty: TypeId, class: Option<dartforge_elements::model::ClassId>) -> bool {
        matches!(self.table.get(ty), Type::Interface { class: c, .. } if Some(*c) == class)
    }

    pub fn is_void(&self, ty: TypeId) -> bool {
        ty == self.core.void_
    }

    /// Representation of a Dart type (R1, `docs/NATIVO-PLANO.md` §6.2).
    ///
    /// Only **non-nullable** `int`, `double` and `bool` are scalars; any
    /// nullable type (`int?` included), `num`, `Object`, `dynamic` and
    /// type parameters are `Ref` — `Type` included: it is the canonical object
    /// of the RTI (`lower/rti.rs`).
    /// The HIR type of the return of function `fid` (declared or inferred). A
    /// synchronous `void` function with a `=> e` body returns the value of `e` (`Ref`):
    /// the `void` is only static, and whoever calls through `dynamic` or `Function`
    /// receives the value, as in the VM (the `handleSpace` of `intl`, `void f() =>
    /// cond ? '' : error()`, kept in a `Map<String, Function>` and called
    /// to write the result; docs/NATIVO-PROJETOS-REAIS.md C23). Direct
    /// callers ignore the value.
    pub fn hir_return(&self, fid: usize) -> crate::hir::Type {
        let Some(d) = self.outline.functions.get(fid) else {
            return crate::hir::Type::Ref;
        };
        let t = self.to_hir_type(d.return_type);
        if t == crate::hir::Type::Void
            && (self.edit_gives_result(fid) || self.arrow_void(fid) || self.void_returns_value(fid))
        {
            crate::hir::Type::Ref
        } else {
            t
        }
    }

    /// An edit may give the `void` function `fid` of the program one of the bodies that
    /// hand a value back, or take it away. In a session that gets edits it always returns
    /// `Ref`: with another return type the function would have another entry, and the code
    /// of the earlier versions would go on calling the old one.
    fn edit_gives_result(&self, fid: usize) -> bool {
        let f = &self.program.functions[fid];
        self.open_text
            && f.kind == dartforge_elements::model::FunctionKind::Function
            && !f.external
            && !(f.class.is_none() && self.symbol_name(f.name) == "main")
            && !self.program.library(f.library).is_sdk
    }

    /// A `void` function or method whose value the VM still hands back (a
    /// `void` result is a value, the one of the `return e` that reached it):
    /// its block body has a `return e;`, or — for an instance method — an
    /// override in the program has a non-`void` return type or such a body.
    /// It returns `Ref`, so that a caller typed by the declaration gets the
    /// value of the override that ran (`void/void_check`: `void foo() { return
    /// bar(); }` with `int bar()` in a subclass, seen as `dynamic`).
    fn void_returns_value(&self, fid: usize) -> bool {
        if let Some(&r) = self
            .void_value_memo
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&fid)
        {
            return r;
        }
        let r = self.void_returns_value_without_memo(fid);
        self.void_value_memo
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(fid, r);
        r
    }

    fn void_returns_value_without_memo(&self, fid: usize) -> bool {
        let f = &self.program.functions[fid];
        if f.kind != dartforge_elements::model::FunctionKind::Function
            || (f.class.is_none() && self.symbol_name(f.name) == "main")
            || f.extension.is_some()
            || self.program.library(f.library).is_sdk
        {
            return false;
        }
        if self.returns_expression(fid) {
            return true;
        }
        let Some(class) = f.class.filter(|_| !f.static_) else {
            return false;
        };
        let name = self.symbol_name(f.name).to_string();
        crate::lower::sdk_source::implementations(self, class, &name)
            .into_iter()
            .any(|i| match i {
                crate::lower::sdk_source::Implementation::Function(g)
                | crate::lower::sdk_source::Implementation::Application(g, _) => {
                    g != fid
                        && (self.outline.functions.get(g).is_some_and(|d| {
                            self.to_hir_type(d.return_type) != crate::hir::Type::Void
                        }) || self.arrow_void(g)
                            || self.returns_expression(g))
                }
                _ => false,
            })
    }

    /// The block body of `fid` has a `return e;` (a textual check: a `return`
    /// with an operand inside a nested function counts too, which only widens
    /// the return to `Ref`).
    fn returns_expression(&self, fid: usize) -> bool {
        let f = &self.program.functions[fid];
        let dartforge_elements::model::FunctionRef::Function { unit, function } = f.node else {
            return false;
        };
        let u = self.program.unit(unit);
        let func_decl = u.ast.function(function);
        if !matches!(
            func_decl.body,
            dartforge_frontend::ast::FunctionBody::Block(_)
        ) || func_decl.modifier != dartforge_frontend::ast::AsyncModifier::None
        {
            return false;
        }
        let Some(text) = u.source.get(func_decl.span.start..func_decl.span.end) else {
            return false;
        };
        let bytes = text.as_bytes();
        let mut from = 0;
        while let Some(i) = text[from..].find("return") {
            let at = from + i;
            let before = at.checked_sub(1).map(|j| bytes[j]);
            let after = text[at + 6..].trim_start().bytes().next();
            let word = before
                .is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'$'))
                && text[at + 6..]
                    .bytes()
                    .next()
                    .is_none_or(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'$'));
            if word && after.is_some_and(|b| b != b';') {
                return true;
            }
            from = at + 6;
        }
        false
    }

    /// A synchronous `void f() => e;` or a `void f() async`, an ordinary function or
    /// method (not a getter, setter, operator or constructor). See [`Self::hir_return`].
    fn arrow_void(&self, fid: usize) -> bool {
        let f = &self.program.functions[fid];
        // `main` is called by the entry as `void` (`lower/mod.rs`).
        if f.kind != dartforge_elements::model::FunctionKind::Function
            || (f.class.is_none() && self.symbol_name(f.name) == "main")
        {
            return false;
        }
        let dartforge_elements::model::FunctionRef::Function { unit, function } = f.node else {
            return false;
        };
        let func_decl = self.program.unit(unit).ast.function(function);
        // A `void f() async` returns its `Future` too, as in the VM: a caller
        // that sees it as `Function` (`asyncTest(f)`) awaits it.
        let modifier = func_decl.modifier;
        modifier == dartforge_frontend::ast::AsyncModifier::Async
            || (matches!(
                func_decl.body,
                dartforge_frontend::ast::FunctionBody::Expression(_)
            ) && modifier == dartforge_frontend::ast::AsyncModifier::None)
    }

    pub fn to_hir_type(&self, ty: TypeId) -> crate::hir::Type {
        let ty = self.erase(ty);
        if self.is_void(ty) {
            return crate::hir::Type::Void;
        }
        let Type::Interface {
            class, nullable, ..
        } = self.table.get(ty)
        else {
            return crate::hir::Type::Ref;
        };
        let cls = &self.program.classes[class.0 as usize];
        if *nullable || !self.program.library(cls.library).is_sdk {
            return crate::hir::Type::Ref;
        }
        match self.symbol_name(cls.name) {
            "int" => crate::hir::Type::I64,
            "double" => crate::hir::Type::F64,
            "bool" => crate::hir::Type::I1,
            _ => crate::hir::Type::Ref,
        }
    }

    /// Declared (or inferred) type of the local variable whose name starts at
    /// `offset` (R6).
    pub fn local_type(&self, unit: UnitId, offset: usize) -> Option<TypeId> {
        self.semantic_local_type(unit, offset)
            .map(|t| self.erase(t))
    }

    /// Classifies the static obligation; None still requires proof in the lowering.
    pub(crate) fn classify_finalizable(&self, ty: TypeId) -> Option<bool> {
        crate::finalizables::classify(
            self.table,
            &self.outline.hierarchy,
            self.finalizable_class,
            self.core.future_class,
            ty,
        )
    }

    /// Obligation of a receiver whose class identity is already known.
    pub(crate) fn classify_finalizable_class(
        &self,
        cls: dartforge_elements::model::ClassId,
    ) -> Option<bool> {
        crate::finalizables::classify_receiver(
            self.table,
            &self.outline.hierarchy,
            self.finalizable_class,
            self.core.future_class,
            cls,
        )
    }

    /// Static type of this in the member: the class or the on type of an extension.
    pub(crate) fn classify_this(&self, fid: usize) -> Option<bool> {
        let f = self.program.functions.get(fid)?;
        if let Some(e) = f.extension {
            self.classify_finalizable(self.outline.extensions.get(e.0 as usize)?.on)
        } else {
            f.class.and_then(|c| self.classify_finalizable_class(c))
        }
    }

    /// Original Dart type of the declaration, before erasure to a representation.
    /// Lexical obligations depend on the static identity, including extension
    /// types; absence in the table does not prove the absence of those obligations.
    pub(crate) fn semantic_local_type(&self, unit: UnitId, offset: usize) -> Option<TypeId> {
        self.bodies.units.get(unit.0 as usize)?.local_type(offset)
    }
}

/// The ids of the classes of the compiled SDK: `(library, class) → id`, and the
/// first free id after them (where the program ones start).
#[derive(Debug, Clone, Default)]
pub struct IdTable {
    pub ids: std::collections::HashMap<(String, String), u32>,
    pub next_item: u32,
    /// The record shapes with a named field of the SDK, in the order of their ids
    /// ([`Context::record_shapes`]).
    pub shapes: Vec<(usize, Vec<String>)>,
}

impl IdTable {
    /// The table as text: one `id\tlibrary\tclass` line per class, one
    /// `shape\tpositionals\tnames` line per record shape and a last
    /// `proximo\t<n>` line.
    pub fn to_text(&self) -> String {
        let mut v: Vec<_> = self.ids.iter().collect();
        v.sort_by_key(|(_, id)| **id);
        let mut t = String::new();
        for ((lib, name), id) in v {
            t.push_str(&format!("{id}\t{lib}\t{name}\n"));
        }
        for (positional, names) in &self.shapes {
            t.push_str(&format!("shape\t{positional}\t{}\n", names.join(",")));
        }
        t.push_str(&format!("proximo\t{}\n", self.next_item));
        t
    }

    /// Reads the text of [`IdTable::to_text`].
    pub fn from_string(t: &str) -> Option<Self> {
        let mut table = IdTable::default();
        for line in t.lines() {
            let mut parts = line.split('\t');
            let a = parts.next()?;
            if a == "proximo" {
                table.next_item = parts.next()?.parse().ok()?;
                continue;
            }
            if a == "shape" {
                let positional = parts.next()?.parse().ok()?;
                let names = parts.next()?.split(',').map(str::to_string).collect();
                table.shapes.push((positional, names));
                continue;
            }
            let id: u32 = a.parse().ok()?;
            let lib = parts.next()?.to_string();
            let name = parts.next()?.to_string();
            table.ids.insert((lib, name), id);
        }
        (table.next_item > 0).then_some(table)
    }
}

/// The record shapes with a named field in the libraries that `wanted` accepts:
/// literals, patterns and types of all their units (the whole set, before the
/// lowering — an untyped access `r.x` tests all those that have `x`).
fn record_shapes_of(
    program: &Program,
    interner: &Interner,
    wanted: impl Fn(LibraryId) -> bool,
) -> std::collections::BTreeSet<(usize, Vec<String>)> {
    let mut shapes = std::collections::BTreeSet::new();
    for u in &program.units {
        // The libraries of Dart 3.6 have no such record.
        let library = program.library(u.library);
        if !wanted(u.library)
            || library.is_sdk
                && library.features.version() == dartforge_frontend::LanguageVersion::FLOOR
        {
            continue;
        }
        for e in &u.ast.exprs {
            if let dartforge_frontend::ast::ExprKind::Record {
                positional, named, ..
            } = &e.kind
                && !named.is_empty()
            {
                let mut n: Vec<String> = named
                    .iter()
                    .map(|(k, _)| interner.resolve(k.sym).to_string())
                    .collect();
                n.sort();
                shapes.insert((positional.len(), n));
            }
        }
        for p in &u.ast.patterns {
            if let dartforge_frontend::ast::PatternKind::Record { fields } = &p.kind {
                let mut npos = 0;
                let mut n = Vec::new();
                for f in fields.iter() {
                    match f.name {
                        Some(k) => n.push(interner.resolve(k.sym).to_string()),
                        None => {
                            // `:x` — the name is that of the variable inside the field.
                            let text = &u.source[f.span.start..f.span.end];
                            if text.trim_start().starts_with(':')
                                && let Some(s) = pattern_variable_name(&u.ast, f.pattern)
                            {
                                n.push(interner.resolve(s).to_string());
                            } else {
                                npos += 1;
                            }
                        }
                    }
                }
                if !n.is_empty() {
                    n.sort();
                    shapes.insert((npos, n));
                }
            }
        }
        for t in &u.ast.types {
            if let dartforge_frontend::ast::TypeKind::Record { positional, named } = &t.kind
                && !named.is_empty()
            {
                let mut n: Vec<String> = named
                    .iter()
                    .map(|(k, _)| interner.resolve(k.sym).to_string())
                    .collect();
                n.sort();
                shapes.insert((positional.len(), n));
            }
        }
    }
    shapes
}

/// Numbers the classes of the SDK libraries that `compiled` marks, in
/// (library, class) order, starting from 1, skipping 1000–1012 (the runtime
/// ids). It is the single source of the SDK ids: the SDK module computes it with
/// every library loaded, and the program receives the same table.
pub fn sdk_class_ids(program: &Program, interner: &Interner, compiled: &[bool]) -> IdTable {
    let mut keys: Vec<(String, String)> = program
        .classes
        .iter()
        .filter(|c| compiled[c.library.0 as usize] && program.library(c.library).is_sdk)
        .map(|c| {
            (
                program.library(c.library).uri.clone(),
                interner.resolve(c.name).to_string(),
            )
        })
        .collect();
    keys.sort();
    let mut table = IdTable::default();
    // The classes the runtime knows have the fixed cid of the layout contract
    // (docs/NATIVO-ESPACO-UNIFICADO.md §2.4, `layout::cid::FROM_SDK`): 1–127 stay
    // reserved (those that do not exist in the loaded SDK have no instances) and the
    // others start at `FIRST_FREE_CID`, skipping 1000–1012.
    let fixed_set: std::collections::HashMap<(&str, &str), u32> =
        dartforge_runtime::layout::cid::SDK_CLASSES
            .iter()
            .map(|&(c, lib, name)| ((lib, name), c as u32))
            .collect();
    let mut next = dartforge_runtime::layout::FIRST_FREE_CID as u32;
    for k in keys {
        if let Some(&c) = fixed_set.get(&(k.0.as_str(), k.1.as_str())) {
            table.ids.insert(k, c);
            continue;
        }
        if (1000..=1012).contains(&next) {
            next = 1013;
        }
        table.ids.insert(k, next);
        next += 1;
    }
    table.next_item = next;
    table.shapes = record_shapes_of(program, interner, |lib| {
        compiled[lib.0 as usize] && program.library(lib).is_sdk
    })
    .into_iter()
    .collect();
    table
}

/// The ids of the program classes written into the IR by a generation
/// (`; df.class <id> <library> <class>`, with the parts escaped by
/// [`escape_str`]), by `(library, class)`.
pub fn ir_ids(ir: &str) -> std::collections::HashMap<(String, String), u32> {
    ir.lines()
        .filter_map(|l| {
            let mut p = l.strip_prefix("; df.class ")?.split(' ');
            let id = p.next()?.parse().ok()?;
            Some(((unescape(p.next()?)?, unescape(p.next()?)?), id))
        })
        .collect()
}

/// The subtyping edges `(child, parent)` written into the IR by a generation
/// (`; df.cone-parent <child> <parent>`).
pub fn ir_edges(ir: &str) -> Vec<(u32, u32)> {
    ir.lines()
        .filter_map(|l| {
            let (child, parent) = l.strip_prefix("; df.cone-parent ")?.split_once(' ')?;
            Some((child.parse().ok()?, parent.parse().ok()?))
        })
        .collect()
}

/// The ids in the lines `<prefix> <id>` written into the IR by a generation: the
/// classes with strangers (`; df.former`) and those that some generation could
/// create an object of (`; df.made`).
pub fn ir_class_list(ir: &str, prefix: &str) -> Vec<u32> {
    ir.lines()
        .filter_map(|l| l.strip_prefix(prefix)?.strip_prefix(' ')?.parse().ok())
        .collect()
}

/// The record shapes of the program written into the IR by a generation
/// (`; df.shape <positionals> <names>`), in the order of their ids.
pub fn ir_shapes(ir: &str) -> Vec<(usize, Vec<String>)> {
    ir.lines()
        .filter_map(|l| {
            let (positional, names) = l.strip_prefix("; df.shape ")?.split_once(' ')?;
            Some((
                positional.parse().ok()?,
                names.split(',').map(str::to_string).collect(),
            ))
        })
        .collect()
}

/// The inverse of [`escape_str`].
pub fn unescape(part: &str) -> Option<String> {
    let b = part.as_bytes();
    let mut v = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            v.push(u8::from_str_radix(part.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            v.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(v).ok()
}

/// The `main` that the entry library exports (see [`Context::entry_main`]).
pub fn entry_main(program: &Program, interner: &Interner) -> Option<usize> {
    let name = interner.lookup("main")?;
    let binding = program.library(program.entry?).exported.get(&name)?;
    match binding.getter? {
        dartforge_elements::model::Element::Function(f)
            if program.functions[f.0 as usize].class.is_none()
                && program.functions[f.0 as usize].extension.is_none()
                && program.functions[f.0 as usize].kind
                    == dartforge_elements::model::FunctionKind::Function =>
        {
            Some(f.0 as usize)
        }
        _ => None,
    }
}

/// See [`Context::mixed_in`].
fn mixed_in_classes(
    program: &Program,
) -> std::collections::HashSet<dartforge_elements::model::ClassId> {
    let mut set = std::collections::HashSet::new();
    let mut pending: Vec<_> = program
        .classes
        .iter()
        .flat_map(|c| c.mixin_classes.iter().copied())
        .collect();
    while let Some(m) = pending.pop() {
        if set.insert(m) {
            pending.extend(program.classes[m.0 as usize].mixin_classes.iter().copied());
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_is_not_named_like_a_family_of_symbols() {
        for (path, name) in [
            ("main.dart", "main.dart"),
            ("sub/rti", "sub/rti"),
            ("rti", "./rti"),
            ("_x", "./_x"),
            ("42", "./42"),
            ("dart:core.dart", "./dart:core.dart"),
            ("package:a/b.dart", "./package:a/b.dart"),
        ] {
            assert_eq!(relative_library_name(path), name);
        }
        for family in ["rti", "mt", "seln", "seld", "img", "arc", "specialized"] {
            let symbol = format!("df.{}.", escape_str(&relative_library_name(family)));
            assert!(!symbol.starts_with(&format!("df.{family}.")));
        }
    }

    /// Only Windows separates directories with it.
    #[cfg(not(windows))]
    #[test]
    fn a_backslash_is_part_of_the_name_of_a_file() {
        assert_eq!(relative_library_name("a\\b.dart"), "a\\b.dart");
        assert_eq!(relative_library_name(".\\foo"), ".\\foo");
    }

    /// The cache on disk keeps the order of the shapes: it is their id.
    #[test]
    fn the_id_table_comes_back_from_its_text() {
        let mut table = IdTable::default();
        table.ids.insert(("dart:core".into(), "Uri".into()), 128);
        table.next_item = 129;
        assert!(!table.to_text().contains("shape"));
        table.shapes = vec![
            (0, vec!["parameters".into(), "value".into()]),
            (2, vec!["x".into()]),
        ];
        let again = IdTable::from_string(&table.to_text()).expect("table");
        assert_eq!(again.shapes, table.shapes);
        assert_eq!(again.ids, table.ids);
        assert_eq!(again.next_item, 129);
    }
}
