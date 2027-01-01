//! Collection literals with control elements (P3): `...e`, `...?e`,
//! `?e`, `if (c) e else f`, `for (…) e`, and the set literal.
//!
//! The specification (§17.9 "Collection literals") evaluates the elements in
//! order and appends each produced value; `...e` appends the elements of
//! `e` (`...?e` ignores null); `if` and `for` produce zero or more values. The
//! list literal with only expressions stays on the direct allocation
//! (`AllocList`, `llvm/ir_lists.rs`); the others start empty (the
//! `_GrowableList` of the literal, the source `_Map`/`_Set`) and append.

use super::fn_builder::FnBuilder;
use crate::hir::*;
use dartforge_diagnostics::Span;
use dartforge_frontend::ast::{self, CollectionElement, ExprId, ForInit};
use dartforge_types::table::TypeId;

/// From how many elements a constant literal goes in chunks
/// (`FnBuilder::fill_in_chunks`).
const CHUNK_THRESHOLD: usize = 256;
/// Up to how many elements a list literal is allocated at once (`AllocList`), with
/// all its elements in the frame: about 40 bytes for each one at `-O0`. A larger one
/// is allocated first, with its final length, and each element is written in it as
/// soon as it has its value: the frame does not grow with a buffer. At once, 25 000
/// elements would take the 1 MiB of the main thread on Windows.
const LITERAL_AT_ONCE: usize = 1024;
/// The same in production: what the inline allocation takes (`inline_list_literal`).
/// Past it, the elements would go to a buffer and from there to the list, by a call.
const LITERAL_INLINE: usize = dartforge_runtime::layout::TLAB_N - 1;
/// How many elements each auxiliary function of a chunked literal evaluates.
const LITERAL_CHUNK: usize = 128;

/// Which collection the literal builds.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Collection {
    List,
    Set,
    Map,
}

/// Appends the `int` item `v` to a literal table in its shortest form: `b`, `h`
/// or `w` with 1, 2 or 4 signed bytes, otherwise `i` with 8
/// (`dartforge_list_from_table`); the tables of `unorm_dart` are mostly small
/// code points and counts.
fn push_table_int(data: &mut Vec<u8>, v: i64) {
    if let Ok(x) = i8::try_from(v) {
        data.push(b'b');
        data.push(x as u8);
    } else if let Ok(x) = i16::try_from(v) {
        data.push(b'h');
        data.extend_from_slice(&x.to_le_bytes());
    } else if let Ok(x) = i32::try_from(v) {
        data.push(b'w');
        data.extend_from_slice(&x.to_le_bytes());
    } else {
        data.push(b'i');
        data.extend_from_slice(&v.to_le_bytes());
    }
}

/// A function a literal table cites (`g` + index): the canonical getter of a
/// constant, or the creation of the empty collection of a nested literal.
enum TableGetter {
    Constant(ExprId),
    Empty(Collection, TypeId),
}

/// A literal as data ([`FnBuilder::fill_from_table`]).
#[derive(Default)]
struct TableEncoding {
    /// The items, in order (the format of `dartforge_list_from_table_g`).
    data: Vec<u8>,
    getters: Vec<TableGetter>,
    /// The getter of each nested literal type, shared by its literals.
    makers: std::collections::HashMap<(Collection, TypeId), u32>,
    /// One word per item: `-1` for a leaf, the number of elements (entries) of
    /// a nested literal.
    shape: Vec<i64>,
    /// The word of each `int`, `double` or `bool` item.
    words: Vec<i64>,
    /// Whether an item is a string.
    strings: bool,
}

impl<'a, 'c> FnBuilder<'a, 'c> {
    /// Is the `{…}` literal a set (and not a map)? By the static type, or
    /// by the shape of the elements (an empty `{}` is a map).
    pub fn literal_is_set(&self, expr_id: ExprId, elements: &[CollectionElement]) -> bool {
        if let Some(t) = self.ctx.get_type(self.unit_id, expr_id)
            && let dartforge_types::table::Type::Interface { class, .. } = self.ctx.table.get(t)
        {
            match self
                .ctx
                .symbol_name(self.ctx.program.classes[class.0 as usize].name)
            {
                "Set" | "LinkedHashSet" => return true,
                "Map" | "LinkedHashMap" => return false,
                _ => {}
            }
        }
        fn leaf(el: &CollectionElement) -> Option<bool> {
            match el {
                CollectionElement::Expression(_) | CollectionElement::NullAwareExpression(_) => {
                    Some(true)
                }
                CollectionElement::MapEntry { .. } => Some(false),
                CollectionElement::If { then, .. } => leaf(then),
                CollectionElement::For { body, .. } | CollectionElement::ForIn { body, .. } => {
                    leaf(body)
                }
                CollectionElement::Spread { .. } => None,
            }
        }
        elements.iter().find_map(leaf).unwrap_or(false)
    }

    /// Type arguments inferred for a collection literal, including contextual types.
    pub fn literal_element_types(&self, expr: ExprId) -> Vec<TypeId> {
        match self
            .ctx
            .get_type(self.unit_id, expr)
            .map(|t| self.ctx.table.get(t))
        {
            Some(dartforge_types::table::Type::Interface { args, .. }) => args.to_vec(),
            _ => Vec::new(),
        }
    }

    /// Checks a dynamic element before evaluating the next element. Batch fills and
    /// direct list appends bypass the SDK's covariant entry, so the implicit cast
    /// belongs here, while the literal's destination type is still available.
    pub fn lower_literal_element(
        &mut self,
        ast: &ast::Ast,
        expr: ExprId,
        expected: Option<TypeId>,
    ) -> Operand {
        let value = self.lower_expr(ast, expr);
        // In the context of a pattern (`record_partial_cast` of inference).
        self.implicit_argument_cast(expr, &value);
        self.cast_literal_element(expr, &value, expected);
        value
    }

    /// The cast of `value`, that of the element, key or value `expr` when it
    /// is `dynamic`, to the type `expected` of the literal.
    fn cast_literal_element(&mut self, expr: ExprId, value: &Operand, expected: Option<TypeId>) {
        if !self.is_terminated()
            && self.ctx.get_type(self.unit_id, expr) == Some(self.ctx.core.dynamic_)
            && let Some(expected) = expected.filter(|t| *t != self.ctx.core.dynamic_)
        {
            self.at_value(expr, |s| {
                let ty = s.type_rti(expected);
                s.cast_rti_in(value.clone(), ty, super::rti::CastContext::Implicit);
            });
        }
    }

    /// An element of a list literal built at once (`AllocList`) and its tag. The
    /// storage of the list comes from the tags, and that of its type is what the
    /// runtime wants: a list created in another one is converted each time the literal
    /// is evaluated. So the value takes the representation of the element type
    /// (`dynamic` in a `List<int>`), and a `double` of a `List<num>` is boxed here.
    pub(super) fn literal_element_operand(
        &mut self,
        op: Operand,
        element: Option<Type>,
    ) -> (Operand, u8) {
        let op = match element {
            _ if self.ctx.arc_memory || self.is_terminated() => op,
            Some(scalar @ (Type::I64 | Type::F64 | Type::I1)) => self.coerce(op, scalar),
            Some(Type::Ref) if self.operand_type(&op) == Type::F64 => self.coerce(op, Type::Ref),
            _ => op,
        };
        let tag = self.operand_tag(&op);
        (op, tag)
    }

    /// Only `int`s, or only `bool`s, in a list of references (`List<num>`,
    /// `List<Object>`): one of them boxed makes the literal mixed, whose list is general
    /// from the start and takes the others without a call.
    pub(super) fn general_literal(&mut self, ops: &mut [(Operand, u8)], element: Option<Type>) {
        const REF: u8 = 3;
        if element != Some(Type::Ref) || self.ctx.arc_memory || self.is_terminated() {
            return;
        }
        if let Some((_, tag)) = ops.first()
            && *tag != REF
            && ops.iter().all(|(_, t)| t == tag)
        {
            let boxed = self.coerce(ops[0].0.clone(), Type::Ref);
            ops[0] = (boxed, REF);
        }
    }

    /// An empty collection of the requested type: the `_GrowableList` of the literal (`AllocList`
    /// without elements) or the source `_Map`/`_Set`.
    fn empty_collection(&mut self, typ: Collection) -> Operand {
        match typ {
            Collection::List if self.literal_element != Type::Ref => self.list_of_literal(0),
            Collection::List => self.emit(
                Instruction::AllocList {
                    elements: Vec::new(),
                },
                Type::Ref,
            ),
            _ => self.source_empty_collection(typ == Collection::Map),
        }
    }

    /// The list of a literal with `len` elements still to be written, in the storage
    /// of its type (`literal_element`). Not under ARC.
    fn list_of_literal(&mut self, len: usize) -> Operand {
        use dartforge_runtime::lists::Element;
        let shape = match self.literal_element {
            Type::I64 => Element::Int,
            Type::F64 => Element::Double,
            Type::I1 => Element::Bool,
            _ => Element::General,
        };
        let int = |x: i64| (Operand::Constant(Constant::Int(x)), Type::I64);
        self.list_helper(
            "dartforge_list_literal",
            vec![int(len as i64), int(shape.code())],
            Type::Ref,
        )
    }

    /// Writes the value `v` in the list of the literal: at the position `index`, or
    /// after the last element. Not under ARC.
    fn store_literal_element(&mut self, list: Operand, index: Option<usize>, v: Operand) {
        let kind = self.literal_element;
        let v = self.coerce(v, kind);
        // The word of the compact storage: the `int`, the bits of the `double`, 0 or 1.
        let (word, ty) = match kind {
            Type::F64 => (
                self.emit(
                    Instruction::Bitcast {
                        op: v,
                        to: Type::I64,
                    },
                    Type::I64,
                ),
                Type::I64,
            ),
            Type::I1 => (
                self.emit(
                    Instruction::ZExt {
                        op: v,
                        from: Type::I1,
                        to: Type::I64,
                    },
                    Type::I64,
                ),
                Type::I64,
            ),
            _ => (v, kind),
        };
        let mut args = vec![(list, Type::Ref)];
        if let Some(i) = index {
            args.push((Operand::Constant(Constant::Int(i as i64)), Type::I64));
        }
        args.push((word, ty));
        let helper = match (index, kind) {
            (Some(_), Type::Ref) => "df.list_literal_ref",
            (Some(_), _) => "df.list_literal_word",
            (None, Type::Ref) => "df.list_literal_append_ref",
            (None, _) => "df.list_literal_append_word",
        };
        self.list_helper(helper, args, Type::Void);
    }

    /// Appends a value to the list or to the set. The list is the `_GrowableList`
    /// that the literal just created (still without the reified `E`, written at the end
    /// by whoever lowers the literal), in the storage of its type: the value goes in
    /// directly, without the dispatch nor the covariance check, which the static type
    /// of the element already guarantees. The set uses the `add` of `_Set`.
    fn append(&mut self, target: Operand, typ: Collection, v: Operand) {
        if self.is_terminated() {
            return;
        }
        if typ == Collection::Set {
            self.call_by_name(
                target,
                super::sdk_source::AccessKind::Call,
                "add",
                &[(None, v)],
            );
            return;
        }
        if !self.ctx.arc_memory {
            self.store_literal_element(target, None, v);
            return;
        }
        let v = self.coerce(v, Type::Ref);
        self.emit(
            Instruction::CallRuntime {
                name: "dartforge_list_append".to_string(),
                args: vec![(target, Type::Ref), (v, Type::Ref)],
                ret_ty: Type::Ref,
            },
            Type::Ref,
        );
    }

    /// Appends an entry to the map (the `[]=` of `_Map`).
    fn append_entry(&mut self, target: Operand, k: Operand, v: Operand) {
        self.call_by_name(
            target,
            super::sdk_source::AccessKind::Call,
            "[]=",
            &[(None, k), (None, v)],
        );
    }

    /// The source of a `const {…}` map or set (the literal of the canonical
    /// getter, `const_source_span`) with only plain elements: the keys (and
    /// values) go into the data in order, without hashing
    /// (`_HashVMBase._dfConstAdd`); `_ConstMap._fromSource` /
    /// `_ConstSet._fromSource` adopt the data and index it lazily with the
    /// canonical hash. As in the VM, where the constant is built by the front
    /// end, building it never runs a `hashCode` or `==` the key class
    /// overrides (`const/map_hashcode_override`); the front end already
    /// rejected repeated keys.
    fn fill_constant_source(
        &mut self,
        ast: &ast::Ast,
        target: Operand,
        typ: Collection,
        elements: &[CollectionElement],
        span: Span,
        expected: &[TypeId],
    ) -> bool {
        if typ == Collection::List || self.const_source_span != Some(span) {
            return false;
        }
        self.const_source_span = None;
        let plain = elements.iter().all(|el| {
            matches!(
                (el, typ),
                (
                    CollectionElement::MapEntry {
                        null_aware_key: false,
                        null_aware_value: false,
                        ..
                    },
                    Collection::Map,
                ) | (CollectionElement::Expression(_), Collection::Set)
            )
        });
        let add = self
            .ctx
            .sdk_class("_compact_hash", "_HashVMBase")
            .and_then(|c| {
                let sym = self.ctx.interner.lookup("_dfConstAdd")?;
                let f = self.ctx.program.classes[c.0 as usize]
                    .instance_members
                    .get(&sym)?;
                super::members::has_body(self.ctx, f.0 as usize).then_some(f.0 as usize)
            });
        let (true, Some(add)) = (plain, add) else {
            return false;
        };
        for el in elements {
            let parts: Vec<ExprId> = match el {
                CollectionElement::MapEntry { key, value, .. } => vec![*key, *value],
                CollectionElement::Expression(e) => vec![*e],
                _ => unreachable!("checked above"),
            };
            for (index, e) in parts.into_iter().enumerate() {
                let x = self.lower_literal_element(ast, e, expected.get(index).copied());
                if self.is_terminated() {
                    return true;
                }
                let x = self.coerce(x, Type::Ref);
                let args = self.match_args(add, &[(None, x)]);
                self.call_direct(add, Some(target.clone()), args);
            }
        }
        true
    }

    /// A collection literal with control elements (or a set literal).
    pub fn lower_collection_literal(
        &mut self,
        ast: &ast::Ast,
        typ: Collection,
        elements: &[CollectionElement],
        span: Span,
        expected: &[TypeId],
    ) -> Operand {
        let element = match expected.first() {
            Some(&t) if typ == Collection::List && !self.ctx.arc_memory => {
                match self.ctx.to_hir_type(t) {
                    scalar @ (Type::I64 | Type::F64 | Type::I1) => scalar,
                    _ => Type::Ref,
                }
            }
            _ => Type::Ref,
        };
        let outer = std::mem::replace(&mut self.literal_element, element);
        let collection = self.fill_collection_literal(ast, typ, elements, span, expected);
        self.literal_element = outer;
        collection
    }

    /// [`FnBuilder::lower_collection_literal`], with `literal_element` already known.
    fn fill_collection_literal(
        &mut self,
        ast: &ast::Ast,
        typ: Collection,
        elements: &[CollectionElement],
        span: Span,
        expected: &[TypeId],
    ) -> Operand {
        // Only plain elements: the list has its final length from the start.
        let plain = typ == Collection::List
            && !self.ctx.arc_memory
            && (elements.iter()).all(|e| matches!(e, CollectionElement::Expression(_)));
        // A list is created when it is known how it is filled.
        let target =
            (typ != Collection::List || self.ctx.arc_memory).then(|| self.empty_collection(typ));
        if let Some(target) = &target
            && self.fill_constant_source(ast, target.clone(), typ, elements, span, expected)
        {
            return target.clone();
        }
        if let Some(filled) = self.fill_from_table(ast, target.clone(), typ, elements, span) {
            return filled;
        }
        let target = match target {
            Some(target) => target,
            None if plain => self.list_of_literal(elements.len()),
            None => self.empty_collection(typ),
        };
        if self.fill_in_chunks(ast, target.clone(), typ, elements, span) {
            return target;
        }
        if self.fill_map_at_once(ast, target.clone(), typ, elements, expected) {
            return target;
        }
        if plain {
            for (i, el) in elements.iter().enumerate() {
                if let CollectionElement::Expression(e) = el {
                    let v = self.lower_literal_element(ast, *e, expected.first().copied());
                    if self.is_terminated() {
                        break;
                    }
                    self.store_literal_element(target.clone(), Some(i), v);
                }
            }
            return target;
        }
        for el in elements {
            self.collection_element(ast, target.clone(), typ, el, span, expected);
        }
        target
    }

    /// A large literal of only strings, bools and null (the name and entity
    /// tables of real packages) becomes DATA: the elements in a byte
    /// table that the runtime converts into a list
    /// (`dartforge_list_from_table`), and a Dart support function that copies it into the
    /// collection — instead of one `add`/`[]=` call per element, which
    /// made the getter of a 2-thousand-entry constant a function of 50
    /// thousand instructions. Numbers come in through the static type of the literal
    /// (`int` as `i`, `double` as `d`); a number of another static type
    /// (`num`, `Object`: the value is the `int`, but with no guarantee here) keeps the
    /// literal out of the table.
    ///
    /// In a constant context (the getter of a constant), an element that is
    /// another constant (`C(…)`, another literal, `E.value`) comes in as `g` and the
    /// index of its canonical getter (`dfc.<hash>.get`) in a vector of
    /// addresses (`FunctionTable`), which the runtime calls
    /// (`dartforge_list_from_table_g`): large constant maps of
    /// constant values (`{'a': C(1), …}`) did one `[]=` by selector per
    /// entry — 30 MB of IR in 234 getters in new_sali/backend
    /// (docs/NATIVO-PRODUCAO-GRANDE.md §6.5).
    fn fill_from_table(
        &mut self,
        ast: &ast::Ast,
        target: Option<Operand>,
        typ: Collection,
        elements: &[CollectionElement],
        span: Span,
    ) -> Option<Operand> {
        const MINIMUM: usize = 8;
        if elements.len() < MINIMUM {
            return None;
        }
        let mut table = TableEncoding::default();
        for el in elements {
            let ok = match (el, typ) {
                (CollectionElement::Expression(e), Collection::List | Collection::Set) => {
                    self.encode_table_item(ast, *e, true, &mut table)
                }
                (
                    CollectionElement::MapEntry {
                        key,
                        value,
                        null_aware_key: false,
                        null_aware_value: false,
                    },
                    Collection::Map,
                ) => {
                    self.encode_table_item(ast, *key, false, &mut table)
                        && self.encode_table_item(ast, *value, true, &mut table)
                }
                _ => false,
            };
            if !ok {
                return None;
            }
        }
        // The whole list is words of its storage: nothing to box nor to convert.
        // (Under ARC `literal_element` is always `Ref`.)
        if typ == Collection::List
            && self.literal_element != Type::Ref
            && table.words.len() == elements.len()
        {
            return Some(self.list_of_words(&table.words));
        }
        let nested = table.shape.iter().any(|n| *n >= 0);
        let mut getters: Vec<String> = Vec::with_capacity(table.getters.len());
        for (index, getter) in table.getters.iter().enumerate() {
            let symbol = match *getter {
                TableGetter::Constant(e) => self.constant_getter(ast, e),
                TableGetter::Empty(kind, t) => {
                    Some(self.empty_collection_maker(kind, t, span, index))
                }
            };
            getters.push(symbol?);
        }
        let support = match typ {
            _ if nested => "_dartforgeFillNested",
            Collection::List => "_dartforgeFillList",
            Collection::Set => "_dartforgeFillSet",
            Collection::Map => "_dartforgeFillMap",
        };
        let fid = self.top_level_function("dart:_compact_hash", support)?;
        // The values are constants: the list of them is built once and only copied in
        // each evaluation. Not for a map of numbers, which is seldom built twice and
        // whose list would stay. A constant is itself built once.
        let kept = !self.in_const_context
            && !nested
            && getters.is_empty()
            && !self.ctx.arc_memory
            && (typ == Collection::List || table.strings);
        let from_table = |b: &mut Self| {
            let data = b.table_words(&table.data);
            let size = Operand::Constant(Constant::Int(table.data.len() as i64));
            b.emit(
                Instruction::CallRuntime {
                    name: "dartforge_list_from_table".to_string(),
                    args: vec![(data, Type::Ptr), (size, Type::I64)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            )
        };
        let values = if kept {
            let key: String = table.data.iter().map(|b| char::from(*b)).collect();
            let hash = super::closures::hash_name(&format!("table:{key}")) as u64;
            self.generated_constant(&format!("dfc.{hash:016x}"), false, from_table)
        } else if getters.is_empty() {
            from_table(self)
        } else {
            let data = self.table_words(&table.data);
            let size = (
                Operand::Constant(Constant::Int(table.data.len() as i64)),
                Type::I64,
            );
            let fns = self.emit(Instruction::FunctionTable(getters), Type::Ptr);
            self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_list_from_table_g".to_string(),
                    args: vec![(data, Type::Ptr), size, (fns, Type::Ptr)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            )
        };
        // The values as a list are copied at once into that of the literal.
        if typ == Collection::List && !nested && !self.ctx.arc_memory {
            let target = self.empty_collection(typ);
            self.spread_core_list(target.clone(), values);
            return Some(target);
        }
        let target = target.unwrap_or_else(|| self.empty_collection(typ));
        let filled = target.clone();
        let mut evaluated: Vec<super::members::Evaluated> = vec![(None, target), (None, values)];
        if nested {
            // The shape of the tree, in the order of the values: the number of
            // elements (entries, for a map) of each nested literal, `-1` for a
            // leaf; the first word is the literal itself.
            let mut shape = Vec::with_capacity(9 * (table.shape.len() + 1));
            for n in std::iter::once(elements.len() as i64).chain(table.shape.iter().copied()) {
                push_table_int(&mut shape, n);
            }
            let shape_data = self.table_words(&shape);
            let shape_list = self.emit(
                Instruction::CallRuntime {
                    name: "dartforge_list_from_table".to_string(),
                    args: vec![
                        (shape_data, Type::Ptr),
                        (
                            Operand::Constant(Constant::Int(shape.len() as i64)),
                            Type::I64,
                        ),
                    ],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            );
            evaluated.push((None, shape_list));
        }
        let args = self.match_args(fid, &evaluated);
        self.call_direct(fid, None, args);
        Some(filled)
    }

    /// The elements of `source` after those of the list of a literal, copied at once
    /// when it is a core list; the result, an `I8`, tells it. Not under ARC.
    fn spread_core_list(&mut self, list: Operand, source: Operand) -> Operand {
        self.list_helper(
            "dartforge_list_literal_spread",
            vec![(list, Type::Ref), (source, Type::Ref)],
            Type::I8,
        )
    }

    /// The list of a literal whose elements are the constants `words`, in the storage
    /// `literal_element`: data of the narrowest width that holds them all, which the
    /// runtime widens straight into the list. Not under ARC.
    fn list_of_words(&mut self, words: &[i64]) -> Operand {
        let fits = |bits: u32| {
            words
                .iter()
                .all(|w| (*w << (64 - bits)) >> (64 - bits) == *w)
        };
        let width = [1usize, 2, 4]
            .into_iter()
            .find(|w| fits(8 * *w as u32))
            .unwrap_or(8);
        let bytes: Vec<u8> = (words.iter())
            .flat_map(|w| w.to_le_bytes().into_iter().take(width))
            .collect();
        let data = self.table_words(&bytes);
        let list = self.list_of_literal(words.len());
        let width = Operand::Constant(Constant::Int(width as i64));
        self.list_helper(
            "dartforge_list_literal_words",
            vec![
                (list.clone(), Type::Ref),
                (data, Type::Ptr),
                (width, Type::I64),
            ],
            Type::Void,
        );
        list
    }

    /// The bytes of a literal table as a constant vector of words.
    fn table_words(&mut self, bytes: &[u8]) -> Operand {
        let words: Vec<i64> = bytes
            .chunks(8)
            .map(|c| {
                let mut w = [0u8; 8];
                w[..c.len()].copy_from_slice(c);
                i64::from_le_bytes(w)
            })
            .collect();
        self.emit(Instruction::ConstArray(words), Type::Ptr)
    }

    /// Appends element `e` of a literal to `table` ([`FnBuilder::fill_from_table`]);
    /// `false` when it cannot be data.
    ///
    /// A leaf is a number literal (by its STATIC TYPE, which already says whether
    /// the context made an integer literal a `double` — the `Map<int, int>`
    /// tables of `enough_convert`, 30 thousand entries), a string, a bool,
    /// `null` or, in a constant context, another constant (`g` + the index of
    /// its canonical getter).
    ///
    /// Outside a constant context, with `nested`, a nested literal without the
    /// `const` keyword whose elements are themselves table items (the Unicode
    /// tables of `unorm_dart`, `{0: {60: [null, null, {824: 8814}], …}, …}`:
    /// 22 MB of IR in one function of new_sali/backend) is a `g` too, whose
    /// getter creates the empty collection of the literal's type, and the shape
    /// says how many of the following values go into it. Such a literal reads
    /// no local, `this` nor type parameter (its type is closed), and its leaves
    /// run no Dart code: building it from the table produces the same fresh
    /// collections, with the same contents and types, in the same order. A map
    /// key is never a nested literal.
    fn encode_table_item(
        &self,
        ast: &ast::Ast,
        e: ExprId,
        nested: bool,
        table: &mut TableEncoding,
    ) -> bool {
        let number = matches!(
            ast.expr(e).kind,
            ast::ExprKind::Int(_) | ast::ExprKind::Double(_)
        ) || matches!(&ast.expr(e).kind, ast::ExprKind::Unary { op: ast::UnaryOp::Neg, operand }
                if matches!(ast.expr(*operand).kind, ast::ExprKind::Int(_) | ast::ExprKind::Double(_)));
        if number {
            let Some(map_key) = self.constant_key(ast, e, true) else {
                return false;
            };
            let typ = self.ctx.get_type(self.unit_id, e);
            let (int, double) = (Some(self.ctx.core.int), Some(self.ctx.core.double));
            let (negated, key) = match map_key.strip_prefix("neg(") {
                Some(k) => (true, k.strip_suffix(')').unwrap_or(k)),
                None => (false, map_key.as_str()),
            };
            if typ == int
                && let Some(v) = key.strip_prefix("i:").and_then(|v| v.parse::<i64>().ok())
            {
                let v = if negated { v.wrapping_neg() } else { v };
                push_table_int(&mut table.data, v);
                table.words.push(v);
            } else if typ == double
                && let Some(v) = key.strip_prefix("d:").and_then(|v| v.parse::<u64>().ok())
            {
                let v = f64::from_bits(v);
                let bits = if negated { -v } else { v }.to_bits();
                table.data.push(b'd');
                table.data.extend_from_slice(&bits.to_le_bytes());
                table.words.push(bits as i64);
            } else {
                return false;
            }
            table.shape.push(-1);
            return true;
        }
        match &ast.expr(e).kind {
            ast::ExprKind::Null => table.data.push(b'n'),
            ast::ExprKind::Bool(b) => {
                table.data.push(if *b { b't' } else { b'f' });
                table.words.push(i64::from(*b));
            }
            ast::ExprKind::String(s) => {
                let Some(text) = s.constant_value() else {
                    return false;
                };
                let bytes = text.as_bytes();
                table.data.push(b's');
                table.strings = true;
                table
                    .data
                    .extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                table.data.extend_from_slice(bytes);
            }
            ast::ExprKind::List {
                const_: false,
                elements,
                ..
            }
            | ast::ExprKind::SetOrMap {
                const_: false,
                elements,
                ..
            } if nested && !self.in_const_context && !self.ctx.arc_memory => {
                let Some(t) = self.ctx.get_type(self.unit_id, e) else {
                    return false;
                };
                if super::ffi::contains_type_parameter(self.ctx, t) {
                    return false;
                }
                let kind = match &ast.expr(e).kind {
                    ast::ExprKind::List { .. } => Collection::List,
                    _ if self.literal_is_set(e, elements) => Collection::Set,
                    _ => Collection::Map,
                };
                let index = match table.makers.get(&(kind, t)) {
                    Some(i) => *i,
                    None => {
                        let i = table.getters.len() as u32;
                        table.getters.push(TableGetter::Empty(kind, t));
                        table.makers.insert((kind, t), i);
                        i
                    }
                };
                table.data.push(b'g');
                table.data.extend_from_slice(&index.to_le_bytes());
                table.shape.push(elements.len() as i64);
                for el in elements.iter() {
                    let ok = match (el, kind) {
                        (CollectionElement::Expression(x), Collection::List | Collection::Set) => {
                            self.encode_table_item(ast, *x, true, table)
                        }
                        (
                            CollectionElement::MapEntry {
                                key,
                                value,
                                null_aware_key: false,
                                null_aware_value: false,
                            },
                            Collection::Map,
                        ) => {
                            self.encode_table_item(ast, *key, false, table)
                                && self.encode_table_item(ast, *value, true, table)
                        }
                        _ => false,
                    };
                    if !ok {
                        return false;
                    }
                }
                return true;
            }
            _ => {
                if !self.in_const_context || self.constant_key(ast, e, true).is_none() {
                    return false;
                }
                let index = table.getters.len() as u32;
                table.data.push(b'g');
                table.data.extend_from_slice(&index.to_le_bytes());
                table.getters.push(TableGetter::Constant(e));
            }
        }
        table.shape.push(-1);
        true
    }

    /// The function that creates the empty collection of a nested literal of
    /// type `t` ([`FnBuilder::encode_table_item`]), with its type arguments.
    fn empty_collection_maker(
        &mut self,
        kind: Collection,
        t: TypeId,
        span: Span,
        index: usize,
    ) -> String {
        let symbol = format!("{}$nlit{}_{index}", self.func.symbol, span.start);
        let mut g = FnBuilder::new(
            self.ctx,
            self.unit_id,
            symbol.clone(),
            "literal".to_string(),
            Type::Ref,
        );
        let l = g.empty_collection(kind);
        if !g.is_terminated() {
            let l = g.coerce(l, Type::Ref);
            g.define_rti_if_generic(l.clone(), t);
            g.terminate(Terminator::Return(Some(l)));
        }
        self.absorb(g);
        symbol
    }

    /// The map literal with only entries (`{k: v, …}`, without control
    /// elements nor `?`), as the VM builds it: evaluates the keys and the values in
    /// order, keeps them in a list `[k0, v0, k1, v1, …]` (`AllocList`, a single
    /// allocation) and inserts everything at the end. The VM does the same
    /// (`Map._fromLiteral`, runtime/vm/compiler/frontend/kernel_binary_flowgraph.cc):
    /// the `hashCode` and the `==` of the keys only run after all values are
    /// evaluated.
    ///
    /// The insertion is the batch of `_Map._dfFillFromRange(pairs, 0, 2n)`
    /// (`compact_hash.dart`, the `_populateUnsafe` of the JSON decoder): the
    /// index and the data are sized once for `n` entries and the `String`/`int`
    /// keys go in through the runtime (`hash_map_fill`), each one as `_set`
    /// would store it, in order — a repeated key overwrites the value at its
    /// first position —, and a key the runtime does not compare (`double`, an
    /// object with its own `==`) goes through `_set(key, value, _hashCode(key))`
    /// at its turn, so the `hashCode`/`==` calls happen in the same order as
    /// one `[]=` per entry. Before (`_dartforgeFillMap`), each entry was a
    /// `[]=` by selector through the uniform entry with two covariance checks,
    /// and the first one rehashed the fresh map (`_init`); before that it was
    /// the same per entry in the code: the `toMap`/`toJson` of a real backend
    /// are made of that. Outside ARC, which builds the list through the Owned
    /// factory (`ir_lists.rs`).
    fn fill_map_at_once(
        &mut self,
        ast: &ast::Ast,
        target: Operand,
        typ: Collection,
        elements: &[CollectionElement],
        expected: &[TypeId],
    ) -> bool {
        // Up to `LITERAL_CHUNK` entries: the values stay alive (and
        // rooted) until the list, in the frame.
        if typ != Collection::Map
            || elements.len() < 2
            || elements.len() > LITERAL_CHUNK
            || self.ctx.arc_memory
        {
            return false;
        }
        let only_entries = elements.iter().all(|el| {
            matches!(
                el,
                CollectionElement::MapEntry {
                    null_aware_key: false,
                    null_aware_value: false,
                    ..
                }
            )
        });
        if !only_entries {
            return false;
        }
        // The literal is always the default `_Map` (`source_empty_collection`):
        // its batch, or the generic support function if the overlay lacks it.
        let batch = self.ctx.sdk_class("_compact_hash", "_Map").and_then(|c| {
            let sym = self.ctx.interner.lookup("_dfFillFromRange")?;
            let f = self.ctx.program.classes[c.0 as usize]
                .instance_members
                .get(&sym)?;
            super::members::has_body(self.ctx, f.0 as usize).then_some(f.0 as usize)
        });
        let generic = if batch.is_none() {
            match self.top_level_function("dart:_compact_hash", "_dartforgeFillMap") {
                Some(f) => Some(f),
                None => return false,
            }
        } else {
            None
        };
        let mut values: Vec<(Operand, u8)> = Vec::with_capacity(elements.len() * 2);
        for el in elements {
            let CollectionElement::MapEntry { key, value, .. } = el else {
                unreachable!("checked above")
            };
            for (index, e) in [*key, *value].into_iter().enumerate() {
                let x = self.lower_literal_element(ast, e, expected.get(index).copied());
                if self.is_terminated() {
                    return true;
                }
                let tag = self.operand_tag(&x);
                values.push((x, tag));
            }
        }
        let n = values.len() as i64;
        let list = self.emit(Instruction::AllocList { elements: values }, Type::Ref);
        match (batch, generic) {
            (Some(fid), _) => {
                let evaluated: Vec<super::members::Evaluated> = vec![
                    (None, list),
                    (None, Operand::Constant(Constant::Int(0))),
                    (None, Operand::Constant(Constant::Int(n))),
                ];
                let args = self.match_args(fid, &evaluated);
                self.call_direct(fid, Some(target), args);
            }
            (None, Some(fid)) => {
                let evaluated: Vec<super::members::Evaluated> = vec![(None, target), (None, list)];
                let args = self.match_args(fid, &evaluated);
                self.call_direct(fid, None, args);
            }
            (None, None) => unreachable!("checked above"),
        }
        true
    }

    /// A large literal of constant elements that the table does not cover
    /// (integers, enum values, `const`s of other declarations — the
    /// Unicode tables of `bidi`, 16 thousand entries `65: CharacterCategory.lu`).
    ///
    /// In a single function, each element left its argument buffer in the frame
    /// (`[]=` by selector) and, at `-O0`, a spill word per value that crosses
    /// the exception check: the
    /// frame of the getter went past 1 MiB and overflowed the stack of the main
    /// isolate (the main thread of the process, 1 MiB on Windows — the
    /// same reservation as the VM, `OSThread::GetMaxStackSize`,
    /// runtime/vm/os_thread_win.cc:101-104). The VM does not have the problem because
    /// the literal is a vector filled by `StoreIndexed` and a single
    /// `Map._fromLiteral`/`_GrowableList._literal`
    /// (runtime/vm/compiler/frontend/kernel_binary_flowgraph.cc:4051-4140).
    ///
    /// Here the elements go, in order, through auxiliary functions of
    /// [`LITERAL_CHUNK`] elements each (`<function>$lit<pos>_<i>(target)`), which
    /// append to `target` like the common path. Only with constant
    /// elements (the canonical key exists): a constant does not read locals,
    /// `this` nor type parameters, so the evaluation outside the function that
    /// contains the literal is the same, in the same order — and the local `const`s go
    /// along (`local_consts`), reevaluated by the initializer
    /// as in the constant getter.
    fn fill_in_chunks(
        &mut self,
        ast: &ast::Ast,
        target: Operand,
        typ: Collection,
        elements: &[CollectionElement],
        span: Span,
    ) -> bool {
        if elements.len() < CHUNK_THRESHOLD {
            return false;
        }
        let constants = elements.iter().all(|el| match (el, typ) {
            (CollectionElement::Expression(e), Collection::List | Collection::Set) => {
                self.constant_key(ast, *e, true).is_some()
            }
            (
                CollectionElement::MapEntry {
                    key,
                    value,
                    null_aware_key: false,
                    null_aware_value: false,
                },
                Collection::Map,
            ) => {
                self.constant_key(ast, *key, true).is_some()
                    && self.constant_key(ast, *value, true).is_some()
            }
            _ => false,
        });
        if !constants {
            return false;
        }
        let target = self.coerce(target, Type::Ref);
        for (i, chunk) in elements.chunks(LITERAL_CHUNK).enumerate() {
            let symbol = format!("{}$lit{}_{i}", self.func.symbol, span.start);
            let mut g = FnBuilder::new(
                self.ctx,
                self.unit_id,
                symbol.clone(),
                "literal".to_string(),
                Type::Ref,
            );
            g.in_const_context = self.in_const_context;
            g.local_consts = self.local_consts.clone();
            g.literal_element = self.literal_element;
            let p = Operand::Val(g.add_param("alvo".to_string(), Type::Ref));
            for (k, el) in chunk.iter().enumerate() {
                if g.is_terminated() {
                    break;
                }
                // A list already has its length: each element goes in its place.
                if let (CollectionElement::Expression(e), Collection::List, false) =
                    (el, typ, self.ctx.arc_memory)
                {
                    let v = g.lower_literal_element(ast, *e, None);
                    if !g.is_terminated() {
                        g.store_literal_element(p.clone(), Some(i * LITERAL_CHUNK + k), v);
                    }
                    continue;
                }
                g.collection_element(ast, p.clone(), typ, el, span, &[]);
            }
            if !g.is_terminated() {
                g.terminate(Terminator::Return(Some(Operand::Constant(Constant::Null))));
            }
            // Called as a Dart function (`CallStatic`): the Ref return is Owned.
            if self.ctx.arc_memory {
                g.dart_ref_returns.insert(symbol.clone());
            }
            self.absorb(g);
            self.emit_call_with_check(
                Instruction::CallStatic {
                    symbol,
                    args: vec![target.clone()],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            );
        }
        true
    }

    /// Are the elements of a list literal of this length written in it one by one?
    pub(super) fn literal_in_place(&self, len: usize) -> bool {
        let inline = self.ctx.production && !self.ctx.arc_memory;
        len > if inline {
            LITERAL_INLINE
        } else {
            LITERAL_AT_ONCE
        }
    }

    /// Does the list literal with only expressions go through the chunked path?
    /// (large, and every element constant: `fill_in_chunks`).
    pub fn large_literal_is_constant(
        &self,
        ast: &ast::Ast,
        elements: &[CollectionElement],
    ) -> bool {
        elements.len() >= CHUNK_THRESHOLD
            && elements.iter().all(|el| match el {
                CollectionElement::Expression(e) => self.constant_key(ast, *e, true).is_some(),
                _ => false,
            })
    }

    /// `e` names a `const` (top-level or static, of this or of another
    /// unit) whose initializer is a list, set or map literal:
    /// the unit and the literal.
    fn constant_literal(
        &self,
        ast: &ast::Ast,
        e: ExprId,
    ) -> Option<(dartforge_elements::model::UnitId, ExprId)> {
        use dartforge_elements::model::{Element, VariableRef};
        use dartforge_types::resolved::{MemberRef, Resolved};
        if !matches!(
            ast.expr(e).kind,
            ast::ExprKind::Identifier(_) | ast::ExprKind::Property { .. }
        ) {
            return None;
        }
        let vid = match self.ctx.get_resolved(self.unit_id, e)? {
            Resolved::Element(Element::Variable(v)) => *v,
            Resolved::Element(Element::Function(f)) => {
                self.ctx.program.functions[f.0 as usize].variable?
            }
            Resolved::Member {
                member: MemberRef::Variable(v),
                ..
            } => *v,
            Resolved::Member {
                member: MemberRef::Function(f),
                ..
            } => self.ctx.program.functions[f.0 as usize].variable?,
            _ => return None,
        };
        let var = &self.ctx.program.variables[vid.0 as usize];
        if !var.const_ {
            return None;
        }
        let unit_ref = match var.node {
            VariableRef::Field { unit, .. } | VariableRef::TopLevel { unit, .. } => unit,
            _ => return None,
        };
        let mut init = self.variable_initializer_in(vid)?;
        let ast_c = &self.ctx.program.unit(unit_ref).ast;
        while let ast::ExprKind::Parenthesized(x) = &ast_c.expr(init).kind {
            init = *x;
        }
        matches!(
            ast_c.expr(init).kind,
            ast::ExprKind::List { .. } | ast::ExprKind::SetOrMap { .. }
        )
        .then_some((unit_ref, init))
    }

    /// The top-level function `name` of library `uri`.
    pub fn top_level_function(&self, uri: &str, name: &str) -> Option<usize> {
        let lib = self
            .ctx
            .program
            .libraries
            .iter()
            .position(|l| l.uri == uri)?;
        let sym = self.ctx.interner.lookup(name)?;
        let b = self
            .ctx
            .program
            .lookup(dartforge_elements::model::LibraryId(lib as u32), sym)?;
        match b.getter? {
            dartforge_elements::model::Element::Function(f) => Some(f.0 as usize),
            _ => None,
        }
    }

    fn collection_element(
        &mut self,
        ast: &ast::Ast,
        target: Operand,
        typ: Collection,
        el: &CollectionElement,
        span: Span,
        expected: &[TypeId],
    ) {
        match el {
            CollectionElement::Expression(e) => {
                let v = self.lower_literal_element(ast, *e, expected.first().copied());
                if typ == Collection::Map {
                    self.unsupported("expression in a map literal", span);
                    return;
                }
                self.append(target, typ, v);
            }
            CollectionElement::NullAwareExpression(e) => {
                let v = self.lower_expr(ast, *e);
                self.implicit_argument_cast(*e, &v);
                self.if_non_null(v, |s, v| s.append(target.clone(), typ, v));
            }
            CollectionElement::MapEntry {
                key,
                value,
                null_aware_key,
                null_aware_value,
            } => {
                if *null_aware_key || *null_aware_value {
                    // Null-aware elements (3.8): `?k: v` skips the entry,
                    // without evaluating `v`, when `k` is null; `k: ?v` skips
                    // it when `v` is null (`k` already evaluated).
                    let value_then_entry = |s: &mut Self, k: Operand| {
                        if *null_aware_value {
                            let v = s.lower_expr(ast, *value);
                            s.implicit_argument_cast(*value, &v);
                            s.if_non_null(v, |s, v| {
                                s.cast_literal_element(*value, &v, expected.get(1).copied());
                                s.append_entry(target.clone(), k, v);
                            });
                        } else {
                            let v = s.lower_literal_element(ast, *value, expected.get(1).copied());
                            s.append_entry(target.clone(), k, v);
                        }
                    };
                    if *null_aware_key {
                        let k = self.lower_expr(ast, *key);
                        self.implicit_argument_cast(*key, &k);
                        self.if_non_null(k, |s, k| {
                            s.cast_literal_element(*key, &k, expected.first().copied());
                            value_then_entry(s, k);
                        });
                    } else {
                        let k = self.lower_literal_element(ast, *key, expected.first().copied());
                        value_then_entry(self, k);
                    }
                    return;
                }
                let k = self.lower_literal_element(ast, *key, expected.first().copied());
                let v = self.lower_literal_element(ast, *value, expected.get(1).copied());
                self.append_entry(target, k, v);
            }
            CollectionElement::Spread { value, null_aware } => {
                // In a constant context, `...c` of a `const` whose
                // initializer is a literal appends the elements OF THE
                // LITERAL (§17.9.1: the result is the same), instead of reading the
                // global `c`. Reading the global created a cycle when the
                // constant being built has the same canonical key as that
                // of `c` (`const [...c]` with `const c = [1, 2]`): the canonical
                // getter evaluated `c`, whose initializer called the same
                // getter still in progress — the `StackOverflowError` of the reentrant
                // global (corpus/native/120).
                if self.in_const_context
                    && let Some((unit_ref, init)) = self.constant_literal(ast, *value)
                {
                    let ctx = self.ctx;
                    let ast_c = &ctx.program.unit(unit_ref).ast;
                    let element_list = match &ast_c.expr(init).kind {
                        ast::ExprKind::List { elements, .. }
                        | ast::ExprKind::SetOrMap { elements, .. } => elements,
                        _ => unreachable!("constant_literal returns a literal"),
                    };
                    let saved = std::mem::replace(&mut self.unit_id, unit_ref);
                    for el in element_list.iter() {
                        self.collection_element(ast_c, target.clone(), typ, el, span, expected);
                    }
                    self.unit_id = saved;
                    return;
                }
                let source = self.lower_expr(ast, *value);
                let source = self.coerce(source, Type::Ref);
                // `...d` with `d` dynamic: the CFE's desugaring, the cast of
                // the source to `Iterable<dynamic>` (`Map<dynamic, dynamic>`)
                // and the implicit cast of each element to the literal's type.
                if self.dynamic_expression(*value) {
                    let element = |s: &mut Self, v: Operand, t: Option<TypeId>| {
                        if let Some(t) = t.filter(|&t| !super::typed_entry::is_top(s.ctx, t))
                            && !s.is_terminated()
                        {
                            let rti = s.type_rti(t);
                            s.cast_rti_in(v.clone(), rti, super::rti::CastContext::Implicit);
                        }
                        v
                    };
                    let spread_dynamic = |s: &mut Self, f: Operand| {
                        s.at_value(*value, |s| {
                            s.cast_dynamic_spread_source(&f, typ == Collection::Map, *null_aware);
                        });
                        if s.is_terminated() {
                            return;
                        }
                        if typ == Collection::Map {
                            let entries = s.call_by_selector(f, "g:entries".to_string(), &[]);
                            s.iterate_source(entries, &mut |s: &mut Self, e: Operand| {
                                let k = s.call_by_selector(e.clone(), "g:key".to_string(), &[]);
                                let k = element(s, k, expected.first().copied());
                                let v = s.call_by_selector(e, "g:value".to_string(), &[]);
                                let v = element(s, v, expected.get(1).copied());
                                s.append_entry(target.clone(), k, v);
                            });
                        } else {
                            s.iterate_source(f, &mut |s: &mut Self, x: Operand| {
                                let x = element(s, x, expected.first().copied());
                                s.append(target.clone(), typ, x);
                            });
                        }
                    };
                    if *null_aware {
                        self.if_non_null(source, spread_dynamic);
                    } else {
                        spread_dynamic(self, source);
                    }
                    return;
                }
                // `...e` is the `addAll` of the collection (§17.9.1); a core list goes
                // into the list of a literal at once.
                let spread = |s: &mut Self, f: Operand| {
                    let end = (typ == Collection::List && !s.ctx.arc_memory).then(|| {
                        let copied = s.spread_core_list(target.clone(), f.clone());
                        let copied = s.emit(
                            Instruction::ICmp(
                                ICmpOp::Ne,
                                copied,
                                Operand::Constant(Constant::Int(0)),
                            ),
                            Type::I1,
                        );
                        let (end, other) = (s.new_block(), s.new_block());
                        s.terminate(Terminator::CondBranch {
                            cond: copied,
                            then_block: end,
                            else_block: other,
                        });
                        s.set_block(other);
                        end
                    });
                    s.call_by_name(
                        target.clone(),
                        super::sdk_source::AccessKind::Call,
                        "addAll",
                        &[(None, f)],
                    );
                    if let Some(end) = end {
                        if !s.is_terminated() {
                            s.terminate(Terminator::Branch(end));
                        }
                        s.set_block(end);
                    }
                };
                if *null_aware {
                    self.if_non_null(source, spread);
                } else {
                    spread(self, source);
                }
            }
            CollectionElement::If {
                condition,
                case_pattern,
                guard,
                then,
                else_,
            } => {
                let c = self.lower_expr(ast, *condition);
                let b_else = self.new_block();
                let end = self.new_block();
                self.open_scope();
                if let Some(p) = case_pattern {
                    let mut linked = std::collections::HashSet::new();
                    let (c, outer) = self.open_match(c, *condition);
                    let saved = std::mem::replace(&mut self.refutable_pattern, true);
                    self.match_pattern(
                        ast,
                        *p,
                        c,
                        b_else,
                        super::patterns::Linkage::Declare,
                        &mut linked,
                    );
                    self.refutable_pattern = saved;
                    if let Some(g) = guard {
                        let ok = self.lower_condition(ast, *g);
                        let follows = self.new_block();
                        self.terminate(Terminator::CondBranch {
                            cond: ok,
                            then_block: follows,
                            else_block: b_else,
                        });
                        self.set_block(follows);
                    }
                    self.close_match(outer);
                } else {
                    let c = self.to_bool(c);
                    let b_then = self.new_block();
                    self.terminate(Terminator::CondBranch {
                        cond: c,
                        then_block: b_then,
                        else_block: b_else,
                    });
                    self.set_block(b_then);
                }
                self.collection_element(ast, target.clone(), typ, then, span, expected);
                self.close_scope();
                self.terminate(Terminator::Branch(end));
                self.set_block(b_else);
                if let Some(e) = else_ {
                    self.collection_element(ast, target, typ, e, span, expected);
                }
                self.terminate(Terminator::Branch(end));
                self.set_block(end);
            }
            CollectionElement::For {
                init,
                condition,
                updates,
                body,
                ..
            } => {
                self.open_scope();
                match init {
                    Some(ForInit::Variables(list)) => {
                        for var in list.variables.iter() {
                            let ty = self.local_repr_of(var.name.span.start);
                            let v = match var.initializer {
                                Some(i) => {
                                    let v = self.lower_expr(ast, i);
                                    // A `dynamic` initializer of a declared type: the
                                    // implicit cast, as in a `for` statement.
                                    if let Some(tid) =
                                        list.ty.filter(|_| self.dynamic_expression(i))
                                    {
                                        self.check_type_or_throw(
                                            ast.ty(tid),
                                            v.clone(),
                                            super::rti::CastContext::Implicit,
                                        );
                                    }
                                    v
                                }
                                None => Self::zero_value(ty),
                            };
                            self.declare_variable(var.name.sym, var.name.span.start, ty, v);
                        }
                    }
                    Some(ForInit::Expression(e)) => {
                        self.lower_expr(ast, *e);
                    }
                    Some(ForInit::Pattern { pattern, value, .. }) => {
                        let v = self.lower_expr(ast, *value);
                        self.match_irrefutable(
                            ast,
                            *pattern,
                            v,
                            super::patterns::Linkage::Declare,
                            *value,
                        );
                    }
                    None => {}
                }
                let head = self.new_block();
                let fn_body = self.new_block();
                let end = self.new_block();
                self.terminate(Terminator::Branch(head));
                self.set_block(head);
                match condition {
                    Some(c) => {
                        let c = self.lower_condition(ast, *c);
                        self.terminate(Terminator::CondBranch {
                            cond: c,
                            then_block: fn_body,
                            else_block: end,
                        });
                    }
                    None => self.terminate(Terminator::Branch(fn_body)),
                }
                self.set_block(fn_body);
                self.emit_safepoint();
                self.collection_element(ast, target, typ, body, span, expected);
                if let Some(ForInit::Variables(list)) = init {
                    for var in list.variables.iter() {
                        self.renew_cell(var.name.sym);
                    }
                }
                for &u in updates.iter() {
                    self.lower_expr(ast, u);
                }
                self.terminate(Terminator::Branch(head));
                self.set_block(end);
                self.close_scope();
            }
            CollectionElement::ForIn {
                await_: true,
                target: for_target,
                iterable,
                body,
            } => {
                let fn_body: &CollectionElement = body;
                self.lower_await_for_with(ast, for_target, *iterable, span, &mut |s: &mut Self| {
                    s.collection_element(ast, target.clone(), typ, fn_body, span, expected);
                });
            }
            CollectionElement::ForIn {
                target: for_target,
                iterable,
                body,
                ..
            } => {
                let source = self.lower_expr(ast, *iterable);
                self.cast_dynamic_for_in_source(*iterable, &source, false);
                let source = self.coerce(source, Type::Ref);
                let fn_body: &CollectionElement = body;
                self.iterate_source(source, &mut |s: &mut Self, x: Operand| {
                    s.open_scope();
                    s.bind_for_in_target(ast, for_target, x, *iterable, false, span);
                    s.collection_element(ast, target.clone(), typ, fn_body, span, expected);
                    s.close_scope();
                });
            }
        }
    }

    /// `if (v != null) f(v)`.
    fn if_non_null(&mut self, v: Operand, f: impl FnOnce(&mut Self, Operand)) {
        if self.operand_type(&v) != Type::Ref {
            f(self, v);
            return;
        }
        let nn = self.emit(
            Instruction::ICmp(ICmpOp::Ne, v.clone(), Operand::Constant(Constant::Int(0))),
            Type::I1,
        );
        let b = self.new_block();
        let end = self.new_block();
        self.terminate(Terminator::CondBranch {
            cond: nn,
            then_block: b,
            else_block: end,
        });
        self.set_block(b);
        f(self, v);
        self.terminate(Terminator::Branch(end));
        self.set_block(end);
    }

    /// `for (i = 0; i < n; i++) f(i)` with the index in an `alloca` (R6).
    pub fn loop_index(&mut self, n: Operand, f: impl FnOnce(&mut Self, Operand)) {
        let p = self.entry_alloca(Type::I64);
        self.emit(
            Instruction::Store {
                ptr: p.clone(),
                val: Operand::Constant(Constant::Int(0)),
            },
            Type::Void,
        );
        let head = self.new_block();
        let fn_body = self.new_block();
        let end = self.new_block();
        self.terminate(Terminator::Branch(head));
        self.set_block(head);
        let i = self.emit(
            Instruction::Load {
                ptr: p.clone(),
                ty: Type::I64,
            },
            Type::I64,
        );
        let c = self.emit(Instruction::ICmp(ICmpOp::Slt, i.clone(), n), Type::I1);
        self.terminate(Terminator::CondBranch {
            cond: c,
            then_block: fn_body,
            else_block: end,
        });
        self.set_block(fn_body);
        f(self, i.clone());
        let next = self.emit(
            Instruction::Add(i, Operand::Constant(Constant::Int(1))),
            Type::I64,
        );
        self.emit(Instruction::Store { ptr: p, val: next }, Type::Void);
        self.terminate(Terminator::Branch(head));
        self.set_block(end);
    }

    /// Element `i` of a list or set (`for-in`, spread) in
    /// representation `repr` (R5).
    pub fn read_iterable_element(&mut self, source: Operand, i: Operand, repr: Type) -> Operand {
        if repr == Type::Ref {
            return self.emit_call_with_check(
                Instruction::CallRuntime {
                    name: "dartforge_iteravel_get_ref".to_string(),
                    args: vec![(source, Type::Ref), (i, Type::I64)],
                    ret_ty: Type::Ref,
                },
                Type::Ref,
            );
        }
        let bits = self.emit_call_with_check(
            Instruction::CallRuntime {
                name: "dartforge_iteravel_get_bits".to_string(),
                args: vec![(source, Type::Ref), (i, Type::I64)],
                ret_ty: Type::I64,
            },
            Type::I64,
        );
        self.bits_to(bits, repr)
    }
}
