//! The core lists in the unified space (P3, docs/NATIVO-ESPACO-UNIFICADO.md §3.3).
//!
//! `_List` (cid 8) and `_ImmutableList` (9) are `REFS` (the length in word 0, the
//! `Ref` elements after it; cards in large ones) or `RAW` with the compact form in
//! `flags` (`ELEMENT_INT`/`_DOUBLE`/`_BOOL`); `_GrowableList` (10) is an
//! `INSTANCE` with two fields: the length (raw) and the storage (`_List`, `Ref`),
//! like the VM's `GrowableObjectArray` (`raw_object.h:3561-3572`).
//!
//! Rules of this view:
//!
//! * **The class says** fixed (`_List`), unmodifiable (`_ImmutableList`) or growable
//!   (`_GrowableList`); the cid never changes after publication (§2.16). Fixing or
//!   making unmodifiable means copying into a new object ([`Heap::fixed_list_of`],
//!   [`Heap::unmodifiable_list_of`]).
//! * **The shape belongs to the storage** (the `_List` of a `_GrowableList`): only
//!   representation, never semantics. A compact shape that cannot hold the written
//!   value decompacts (§2.16): it builds a rooted general storage with the boxes and
//!   only then swaps, with no allocation between the change of the data and that of
//!   `flags`.
//! * **Every `Ref` write** into a published storage goes through
//!   [`Heap::write_ref`]/[`Heap::write_refs`] (barrier and card); a freshly
//!   allocated storage, still young and without other references, is filled
//!   through [`Heap::words_mut`].
//! * **Collection in the middle:** the allocating methods (`new_*`,
//!   `list_get_ref`, `list_set`, `list_push`, `list_reserve`, `list_adjust_shape`,
//!   `list_copy`, `*_list_of`) root what they hold between two allocations; the
//!   handles the caller holds after the call are the caller's.
//! * **Compaction accepts null.** [`Heap::list_adjust_shape`] is called after the
//!   reified `E` (`int`, `double` or `bool`, non-nullable) is written; a null within
//!   the length only exists before the SDK fills the list (`List<int>.filled`,
//!   `_GrowableList<int>(n)`) and becomes 0/0.0/false. For the same reason, writing
//!   null into a compact list **with a written type** (metadata ≠ 0: the shrinking
//!   `length =` clears the cut positions with null) writes zero instead of
//!   decompacting; without a written type, it decompacts.

use crate::heap::{Heap, Value};
use crate::layout::{self, Ref, cid, flags};

/// The shape of a list's elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    /// `Ref` (`REFS`).
    General,
    /// Unboxed `i64`.
    Int,
    /// `f64` bits.
    Double,
    /// 0/1.
    Bool,
}

impl Element {
    /// The `flags` bits (`FORMAT` and `ELEMENT`) of a storage in this shape.
    pub const fn flags(self) -> u8 {
        match self {
            Element::General => flags::REFS,
            Element::Int => flags::RAW | flags::ELEMENT_INT,
            Element::Double => flags::RAW | flags::ELEMENT_DOUBLE,
            Element::Bool => flags::RAW | flags::ELEMENT_BOOL,
        }
    }

    /// The shape of a storage from its `flags` bits.
    pub const fn from_flags(f: u8) -> Element {
        if f & flags::FORMAT != flags::RAW {
            return Element::General;
        }
        match f & flags::ELEMENT {
            flags::ELEMENT_INT => Element::Int,
            flags::ELEMENT_DOUBLE => Element::Double,
            flags::ELEMENT_BOOL => Element::Bool,
            _ => Element::General,
        }
    }

    /// The ABI code of `dartforge_list_new` (0 general, 1 int, 2 double, 3 bool:
    /// the order of the variants).
    pub const fn code(self) -> i64 {
        match self {
            Element::General => 0,
            Element::Int => 1,
            Element::Double => 2,
            Element::Bool => 3,
        }
    }

    /// The shape of an ABI code; `None` for any other value.
    pub const fn from_code(c: i64) -> Option<Element> {
        match c {
            0 => Some(Element::General),
            1 => Some(Element::Int),
            2 => Some(Element::Double),
            3 => Some(Element::Bool),
            _ => None,
        }
    }

    /// The bits of `v` in this compact shape, if it holds it unboxed.
    fn bits_of(self, v: Value) -> Option<i64> {
        match (self, v) {
            (Element::Int, Value::Int(x)) => Some(x),
            (Element::Double, Value::Double(d)) => Some(d.to_bits() as i64),
            (Element::Bool, Value::Bool(b)) => Some(i64::from(b)),
            _ => None,
        }
    }

    /// The value of the bits `w` of an element in this shape.
    fn value_of(self, w: i64) -> Value {
        match self {
            Element::General => Value::Ref(w),
            Element::Int => Value::Int(w),
            Element::Double => Value::Double(f64::from_bits(w as u64)),
            Element::Bool => Value::Bool(w != 0),
        }
    }
}

/// The elements of a list, cut at the length, in the storage's shape.
#[derive(Clone, Copy)]
pub enum RefElements<'a> {
    General(&'a [i64]),
    Int(&'a [i64]),
    Double(&'a [f64]),
    Bool(&'a [i64]),
}

impl RefElements<'_> {
    /// How many elements.
    pub fn len(&self) -> usize {
        match self {
            RefElements::General(p) | RefElements::Int(p) | RefElements::Bool(p) => p.len(),
            RefElements::Double(p) => p.len(),
        }
    }

    /// No elements?
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Element `i`, unboxed.
    pub fn get(&self, i: usize) -> Value {
        match self {
            RefElements::General(p) => Value::Ref(p[i]),
            RefElements::Int(p) => Value::Int(p[i]),
            RefElements::Double(p) => Value::Double(p[i]),
            RefElements::Bool(p) => Value::Bool(p[i] != 0),
        }
    }
}

/// A core list, read from its headers ([`Heap::raw_list`]). The pointers are good until
/// the list changes its storage; what may collect or run Dart code may do that, so the
/// list is read again after it.
struct RawList {
    /// The word of the length.
    length: *mut i64,
    len: usize,
    /// The `_List` with the elements: the list itself, if it is fixed.
    storage: *mut layout::Header,
    elements: *mut i64,
    capacity: usize,
    shape: Element,
}

/// The storage is not that of a constant of the image.
#[inline]
#[allow(unsafe_code)]
fn assert_writable(list: &RawList) {
    // SAFETY: a live block ([`Heap::raw_list`]).
    let state = unsafe { (*list.storage).state };
    assert!(
        state != layout::state::PERMANENT,
        "compiler bug: write to a static object"
    );
}

impl Heap {
    /// A `_List` or `_ImmutableList` (`cid`) of `len` zeroed elements (null, 0, 0.0
    /// or false, depending on the shape).
    ///
    /// The body always has the card words of a large list (`layout::list_words`),
    /// in the compact shape too: decompacting in place (§2.16) needs them.
    pub fn new_list(&mut self, cid: i32, len: usize, e: Element) -> Ref {
        assert!(
            cid::is_fixed_list(cid),
            "runtime bug: new_list with cid {cid}"
        );
        let mut f = e.flags();
        if layout::has_cards(len) {
            f |= flags::CARDS;
        }
        let h = self.allocate(cid, layout::list_words(len), f);
        // SAFETY: the body of the block just allocated has `list_words(len) ≥ 1`
        // words; word 0 is the length.
        #[allow(unsafe_code)]
        unsafe {
            self.fresh_body(h).write(len as i64)
        };
        h
    }

    /// A `_GrowableList` of `len` zeroed elements and a storage of `capacity`
    /// (at least `len`).
    pub fn new_growable(&mut self, len: usize, capacity: usize, e: Element) -> Ref {
        let data = match self.empty_storage(capacity.max(len), e) {
            Some(shared) => shared,
            None => self.new_list(cid::LIST, capacity.max(len), e),
        };
        // From the TLAB the `_GrowableList` does not collect (`data` has no root
        // yet); otherwise the general allocation, with `data` rooted.
        let h = match self.allocate_from_tlab(
            cid::GROWABLE_LIST,
            layout::instance_words(2),
            flags::INSTANCE,
            2,
        ) {
            Some(h) => h,
            None => self.list_with_roots(&[data], |heap| {
                heap.allocate_instance(cid::GROWABLE_LIST, 2)
            }),
        };
        if self.arc.as_ref().is_none() {
            // A fresh young instance under tracing: no barrier, no ARC
            // accounting, and the zeroed map only gains the bit of the storage.
            let b = (h - layout::HANDLE_OFFSET) as *mut layout::Header;
            // SAFETY: the block just allocated has two inline fields.
            #[allow(unsafe_code)]
            unsafe {
                let f = crate::space::fields_of(b);
                f.write(len as i64);
                f.add(1).write(data);
                (*b).map |= 2;
            }
        } else {
            self.set_field(h, 0, len as i64, false);
            self.set_field(h, 1, data, true);
        }
        h
    }

    /// The shared empty storage of shape `e` ([`Heap::empty_storages`]) when the
    /// capacity is 0 and memory is tracing; created the first time. `None`
    /// otherwise (the caller allocates its own).
    fn empty_storage(&mut self, capacity: usize, e: Element) -> Option<Ref> {
        if capacity != 0 || self.arc.is_some() {
            return None;
        }
        let k = e.code() as usize;
        if self.empty_storages[k] == 0 {
            self.empty_storages[k] = self.new_list(cid::LIST, 0, e);
        }
        Some(self.empty_storages[k])
    }

    /// Is `h` a core list (cid 8, 9 or 10)? No panic for null, a `Smi` or a dead
    /// object.
    pub fn is_list(&self, h: Ref) -> bool {
        layout::is_object(h) && self.is_live_object(h) && cid::is_list(self.header(h).class_id)
    }

    /// The length.
    pub fn list_len(&self, h: Ref) -> usize {
        match self.list_cid(h) {
            cid::GROWABLE_LIST => self.list_growable_field(h, 0) as usize,
            _ => self.words(h)[0] as usize,
        }
    }

    /// The capacity (the storage's length).
    pub fn list_capacity(&self, h: Ref) -> usize {
        let a = self.list_data(h);
        self.words(a)[0] as usize
    }

    /// The shape of the elements (of the storage, in a `_GrowableList`).
    pub fn list_shape(&self, h: Ref) -> Element {
        let a = self.list_data(h);
        Element::from_flags(self.header(a).flags)
    }

    /// The elements, cut at the length.
    #[allow(unsafe_code)]
    pub fn list_elements(&self, h: Ref) -> RefElements<'_> {
        let n = self.list_len(h);
        let a = self.list_data(h);
        let shape = Element::from_flags(self.header(a).flags);
        let p = &self.words(a)[1..1 + n];
        match shape {
            Element::General => RefElements::General(p),
            Element::Int => RefElements::Int(p),
            Element::Bool => RefElements::Bool(p),
            // SAFETY: `i64` and `f64` have the same size and alignment, and every
            // bit pattern is an `f64`; the slice is the same memory, only read.
            Element::Double => RefElements::Double(unsafe {
                std::slice::from_raw_parts(p.as_ptr().cast::<f64>(), n)
            }),
        }
    }

    /// Element `i`, unboxed. Panics if `i` is outside the length.
    pub fn list_get(&self, h: Ref, i: usize) -> Value {
        let n = self.list_len(h);
        assert!(i < n, "runtime bug: element {i} of a list of {n}");
        let a = self.list_data(h);
        let shape = Element::from_flags(self.header(a).flags);
        shape.value_of(self.words(a)[1 + i])
    }

    /// Element `i` in a `Ref` position (boxes the compact one; may collect).
    pub fn list_get_ref(&mut self, h: Ref, i: usize) -> Ref {
        match self.list_get(h, i) {
            Value::Ref(r) => r,
            v => self.to_ref(v),
        }
    }

    /// Writes element `i` (decompacts if the shape does not hold `v`; with a
    /// barrier). Panics if `i` is outside the length. May collect (box,
    /// decompaction).
    pub fn list_set(&mut self, h: Ref, i: usize, v: Value) {
        let n = self.list_len(h);
        assert!(
            i < n,
            "runtime bug: write into element {i} of a list of {n}"
        );
        self.list_write_to_storage(h, i, v);
    }

    /// Appends to the end of a `_GrowableList` (grows if needed: the next capacity
    /// is `(capacity * 2) | 3`, the VM's `_nextCapacity`,
    /// `growable_array.dart:385`). May collect.
    pub fn list_push(&mut self, h: Ref, v: Value) {
        if self.list_push_growing(h, v) {
            return;
        }
        assert_eq!(
            self.list_cid(h),
            cid::GROWABLE_LIST,
            "runtime bug: list_push on a fixed list"
        );
        let len = self.list_len(h);
        let cap = self.list_capacity(h);
        if len == cap {
            let r = match v {
                Value::Ref(r) => r,
                _ => 0,
            };
            self.list_with_roots(&[h, r], |heap| heap.list_reserve(h, (cap * 2) | 3));
        }
        self.set_field(h, 0, (len + 1) as i64, false);
        self.list_write_to_storage(h, len, v);
    }

    /// [`Heap::list_push`] on a full `_GrowableList` under tracing memory, without
    /// the generic accessors (each one revalidates the handle) nor a root frame:
    /// the new storage of `(capacity * 2) | 3` is allocated with the list and the
    /// value in [`Heap::scratch_roots`], the elements copied directly (the
    /// collector does not move objects) and the value written by the usual
    /// path. `false` when it does not apply (ARC, validated handles, not a
    /// growable list with an inline body, or room left), and nothing changed.
    #[allow(unsafe_code)]
    fn list_push_growing(&mut self, h: Ref, v: Value) -> bool {
        use crate::space::fields_of;
        if self.arc.is_some() || self.validate_handles || !layout::is_object(h) {
            return false;
        }
        let b = (h - layout::HANDLE_OFFSET) as *mut layout::Header;
        // SAFETY: an object handle the generated code passed: a live block.
        let (class, flags) = unsafe { ((*b).class_id, (*b).flags) };
        if class != cid::GROWABLE_LIST || flags & flags::OUT_OF_LINE != 0 {
            return false;
        }
        let body = fields_of(b);
        // SAFETY: a `_GrowableList` has two inline fields: the length and the storage.
        let (len, data) = unsafe { (*body as usize, *body.add(1)) };
        let db = (data - layout::HANDLE_OFFSET) as *mut layout::Header;
        // SAFETY: the storage is a live `_List`; word 0 of its body is the capacity.
        let (cap, shape) = unsafe { (*fields_of(db) as usize, Element::from_flags((*db).flags)) };
        if len < cap {
            return false;
        }
        let r = match v {
            Value::Ref(r) => r,
            _ => 0,
        };
        let mark = self.scratch_roots.len();
        self.scratch_roots.push(h);
        self.scratch_roots.push(r);
        let new = self.new_list(cid::LIST, (cap * 2) | 3, shape);
        self.scratch_roots.truncate(mark);
        let nb = (new - layout::HANDLE_OFFSET) as *mut layout::Header;
        // SAFETY: both bodies hold at least `len` elements after word 0; the new
        // storage is fresh (no barrier needed) and distinct from the old one.
        unsafe {
            std::ptr::copy_nonoverlapping(fields_of(db).add(1), fields_of(nb).add(1), len);
        }
        // The value in the new storage: fresh and young, so a `Ref` needs no
        // barrier; a scalar that does not fit the compact shape takes the usual
        // path (which decompacts) after the length and the storage are set.
        let bits = match (shape, v) {
            (Element::General, Value::Ref(r)) => Some(r),
            (Element::General, _) => None,
            (_, Value::Ref(r)) => shape.bits_of(self.value(r)),
            (_, other) => shape.bits_of(other),
        };
        // SAFETY: the list's inline fields; field 1 is already a reference in its
        // map (`new_growable`), field 0 is not. The list may be old: the storage
        // swap remembers it, as `set_field` does.
        unsafe {
            *body.add(1) = new;
            *body = (len + 1) as i64;
            if let Some(bits) = bits {
                *fields_of(nb).add(1 + len) = bits;
            }
        }
        self.objects_remember(b);
        if bits.is_none() {
            self.list_write_to_storage(h, len, v);
        }
        true
    }

    /// [`Heap::list_reserve`] under tracing memory without the generic accessors
    /// nor a root frame (see [`Heap::list_push_growing`]). `false` when it does
    /// not apply, and nothing changed.
    #[allow(unsafe_code)]
    fn list_reserve_direct(&mut self, h: Ref, capacity: usize) -> bool {
        use crate::space::fields_of;
        if self.arc.is_some() || self.validate_handles || !layout::is_object(h) {
            return false;
        }
        let b = (h - layout::HANDLE_OFFSET) as *mut layout::Header;
        // SAFETY: an object handle the generated code passed: a live block.
        let (class, flags) = unsafe { ((*b).class_id, (*b).flags) };
        if class != cid::GROWABLE_LIST || flags & flags::OUT_OF_LINE != 0 {
            return false;
        }
        let body = fields_of(b);
        // SAFETY: a `_GrowableList` has two inline fields: the length and the storage.
        let data = unsafe { *body.add(1) };
        let db = (data - layout::HANDLE_OFFSET) as *mut layout::Header;
        // SAFETY: the storage is a live `_List`; word 0 of its body is the capacity.
        let (cap, shape) = unsafe { (*fields_of(db) as usize, Element::from_flags((*db).flags)) };
        if capacity <= cap {
            return true;
        }
        let mark = self.scratch_roots.len();
        self.scratch_roots.push(h);
        let new = self.new_list(cid::LIST, capacity, shape);
        self.scratch_roots.truncate(mark);
        // SAFETY: the length is read after the allocation (nothing changes it); both
        // bodies hold it; the new storage is fresh and distinct.
        unsafe {
            let len = (*body as usize).min(cap);
            let nb = (new - layout::HANDLE_OFFSET) as *mut layout::Header;
            std::ptr::copy_nonoverlapping(fields_of(db).add(1), fields_of(nb).add(1), len);
            // Field 1 is already a reference in the list's map.
            *body.add(1) = new;
        }
        self.objects_remember(b);
        true
    }

    /// Changes the length of a `_GrowableList` (without a barrier; the storage must
    /// hold `len`).
    pub fn list_set_len(&mut self, h: Ref, len: usize) {
        assert_eq!(
            self.list_cid(h),
            cid::GROWABLE_LIST,
            "runtime bug: length of a fixed list"
        );
        debug_assert!(
            len <= self.list_capacity(h),
            "length {len} beyond the capacity"
        );
        self.set_field(h, 0, len as i64, false);
    }

    /// The storage of a `_GrowableList`; the list itself, if it is fixed or
    /// unmodifiable (generated code's `@df.list_storage`).
    pub fn list_data(&self, h: Ref) -> Ref {
        match self.list_cid(h) {
            cid::GROWABLE_LIST => self.list_growable_field(h, 1),
            _ => h,
        }
    }

    /// Swaps the storage of a `_GrowableList` (with a barrier). `data` is a `_List`.
    pub fn list_set_data(&mut self, h: Ref, data: Ref) {
        assert_eq!(
            self.list_cid(h),
            cid::GROWABLE_LIST,
            "runtime bug: storage of a fixed list"
        );
        debug_assert!(
            cid::is_fixed_list(self.class(data)),
            "the storage is a _List"
        );
        self.set_field(h, 1, data, true);
    }

    /// Ensures storage for `capacity` elements in a `_GrowableList`: a new storage,
    /// of the same shape, with the elements up to the length. Nothing if the capacity
    /// is already enough. May collect.
    pub fn list_reserve(&mut self, h: Ref, capacity: usize) {
        if self.list_reserve_direct(h, capacity) {
            return;
        }
        assert_eq!(
            self.list_cid(h),
            cid::GROWABLE_LIST,
            "runtime bug: reserve on a fixed list"
        );
        if capacity <= self.list_capacity(h) {
            return;
        }
        let shape = self.list_shape(h);
        let new = self.list_with_roots(&[h], |heap| heap.new_list(cid::LIST, capacity, shape));
        let n = self.list_len(h);
        let old_gen = self.list_data(h);
        // Obtain the destination after its ARC snapshot, then check both ranges.
        // The new storage is unpublished; publication below supplies the barrier.
        assert_ne!(old_gen, new, "runtime bug: reserve reused live storage");
        let destination = self.words_mut(new)[1..1 + n].as_mut_ptr();
        let source = self.words(old_gen)[1..1 + n].as_ptr();
        // SAFETY: these checked ranges belong to distinct live allocations of
        // the same shape. No allocation or collection occurs while the pointers
        // are used, and the source storage remains owned by the growable list.
        #[allow(unsafe_code)]
        unsafe {
            std::ptr::copy_nonoverlapping(source, destination, n);
        }
        self.list_set_data(h, new);
    }

    /// Changes the storage's shape, converting the elements in place (§2.15,
    /// §2.16). For the compact shape, only if every element up to the length fits in
    /// it (null counts as 0/0.0/false: see the module header); for the general one,
    /// it decompacts (allocates the boxes). A `_GrowableList` with an empty storage
    /// gets an empty storage of its own in the shape (the empty one is shared, the
    /// SDK's `_emptyList`). May collect.
    pub fn list_adjust_shape(&mut self, h: Ref, e: Element) {
        let current = self.list_shape(h);
        if current == e {
            return;
        }
        let a = self.list_data(h);
        let cap = self.words(a)[0] as usize;
        if self.list_cid(h) == cid::GROWABLE_LIST && cap == 0 {
            let new = self.list_with_roots(&[h], |heap| match heap.empty_storage(0, e) {
                Some(shared) => shared,
                None => heap.new_list(cid::LIST, 0, e),
            });
            self.list_set_data(h, new);
            return;
        }
        if current != Element::General {
            self.list_decompact(h);
            if e == Element::General {
                return;
            }
        }
        self.list_compact(h, e);
    }

    /// The core list `h`, read once from its headers; panics (N4) if it is not one.
    #[inline]
    #[allow(unsafe_code)]
    fn raw_list(&self, h: Ref) -> RawList {
        let list = self.live_block(h);
        // SAFETY: a live block, whose class is checked before its body is read: word 0 of
        // a fixed list is its length, and a `_GrowableList` has its length and its
        // storage, a live fixed list.
        unsafe {
            let class = (*list).class_id;
            assert!(
                cid::is_list(class),
                "runtime bug: core list expected (cid {class}, handle {h})"
            );
            let (length, storage) = if class == cid::GROWABLE_LIST {
                let fields = crate::space::fields_of(crate::space::body(list));
                let storage = (*fields.add(1) - layout::HANDLE_OFFSET) as *mut layout::Header;
                (fields, storage)
            } else {
                (crate::space::fields_of(list), list)
            };
            let words = crate::space::fields_of(storage);
            RawList {
                length,
                len: *length as usize,
                storage,
                elements: words.wrapping_add(1),
                capacity: *words as usize,
                shape: Element::from_flags((*storage).flags),
            }
        }
    }

    /// Copies `n` elements from `of[start..]` to `to[dest..]` (with a barrier; `to`
    /// decompacts if an element does not fit its shape). The ranges are within the
    /// lengths; `of` and `to` may be the same list (the copy is `memmove`'s). May
    /// collect.
    pub fn list_copy(&mut self, of: Ref, start: usize, to: Ref, dest: usize, n: usize) {
        if n == 0 {
            return;
        }
        let (source, target) = (self.raw_list(of), self.raw_list(to));
        assert!(
            n <= source.len && start <= source.len - n && n <= target.len && dest <= target.len - n,
            "runtime bug: copy outside the lists"
        );
        self.list_make_fit(of, start, to, n);
        self.list_copy_fitting(of, start, to, dest, n);
    }

    /// Before a copy of `of[start..start + n]` into `to`: the general shape for `to`, if
    /// one of the elements does not fit the one it has. The shape of `to` changes here or
    /// not at all, never with the copy half done. May collect.
    #[allow(unsafe_code)]
    fn list_make_fit(&mut self, of: Ref, start: usize, to: Ref, n: usize) {
        let (source, target) = (self.raw_list(of), self.raw_list(to));
        if target.shape == source.shape || target.shape == Element::General || n == 0 {
            return;
        }
        let fits = source.shape == Element::General && {
            let typed = self.metadata(to) != 0;
            // SAFETY: the caller checked the range of `of`.
            (0..n).all(|k| {
                let r = unsafe { *source.elements.add(start + k) };
                self.bits_of_ref(target.shape, r, typed).is_some()
            })
        };
        if !fits {
            self.list_with_roots(&[of, to], |heap| heap.list_decompact(to));
        }
    }

    /// The word of `r` in the compact shape `e`, if it holds it. In a list whose type is
    /// known, which is then one of a non-nullable scalar, null is a position that nobody
    /// wrote, or one that was cleared: zero.
    #[inline]
    fn bits_of_ref(&self, e: Element, r: Ref, typed: bool) -> Option<i64> {
        if r == 0 {
            return typed.then_some(0);
        }
        e.bits_of(self.value(r))
    }

    /// The copy of [`Self::list_copy`] after [`Self::list_make_fit`]. The range of `to`
    /// has only to be inside its storage: the elements that [`Self::list_append`] adds
    /// come before the length counts them.
    ///
    /// Nothing allocates, and so nothing collects, between the moment a pointer is read
    /// and the last word it is used for. Only a number that needs a box allocates, one at
    /// a time, with both lists rooted, and the pointers are read again after each one.
    ///
    /// That collection keeps the boxes already in place, though the length of `to` does
    /// not count them yet: a storage is a `_List` whose own length is its capacity, and
    /// the collector goes through all of it (`space::body_refs`). They live by the storage
    /// of `to` alone (`of` has numbers, not boxes), and by `Heap::move_refs`, which
    /// remembers that storage when it is old. Objects do not move. The two lists are never
    /// the same one here: one list has one shape, and copies its words as they are.
    #[allow(unsafe_code)]
    fn list_copy_fitting(&mut self, of: Ref, start: usize, to: Ref, dest: usize, n: usize) {
        let (source, target) = (self.raw_list(of), self.raw_list(to));
        assert!(
            n <= source.capacity
                && start <= source.capacity - n
                && n <= target.capacity
                && dest <= target.capacity - n,
            "runtime bug: copy outside the storages"
        );
        // SAFETY (all below): both ranges were checked against the storages.
        let from = source.elements.wrapping_add(start);
        let into = target.elements.wrapping_add(dest);
        match (source.shape, target.shape) {
            (Element::General, Element::General) => unsafe {
                self.move_refs(target.storage, dest, from, n);
            },
            (a, b) if a == b => {
                assert_writable(&target);
                unsafe { std::ptr::copy(from, into, n) };
            }
            // Two shapes are two storages: nothing overlaps from here on.
            (Element::General, compact) => {
                assert_writable(&target);
                for k in 0..n {
                    // `list_make_fit` saw every one of them fit.
                    let bits = self.bits_of_ref(compact, unsafe { *from.add(k) }, true);
                    unsafe { *into.add(k) = bits.expect("the elements fit") };
                }
            }
            (Element::Int, _)
                if self.arc.as_ref().is_none()
                    && (0..n).all(|k| layout::smi::of(unsafe { *from.add(k) }).is_some()) =>
            {
                // No box and no reference: nothing for the barrier.
                assert_writable(&target);
                for k in 0..n {
                    unsafe { *into.add(k) = (*from.add(k) << 1) | 1 };
                }
            }
            (compact, _) => self.list_with_roots(&[of, to], |heap| {
                for k in 0..n {
                    let bits = unsafe { *heap.raw_list(of).elements.add(start + k) };
                    let boxed = heap.to_ref(compact.value_of(bits));
                    let storage = heap.raw_list(to).storage;
                    unsafe { heap.move_refs(storage, dest + k, &boxed, 1) };
                }
            }),
        }
    }

    /// Room in the `_GrowableList` `to` for `extra` more elements, growing as `add` does.
    /// `false`, with nothing changed, if the heap has none. May collect.
    fn list_make_room(&mut self, to: Ref, extra: usize) -> bool {
        let list = self.raw_list(to);
        let needed = list.len.saturating_add(extra);
        if needed <= list.capacity {
            return true;
        }
        let mut capacity = list.capacity;
        while capacity < needed {
            capacity = capacity.saturating_mul(2) | 3;
        }
        let room = self.has_room(layout::list_words(capacity));
        if room {
            self.list_reserve(to, capacity);
        }
        room
    }

    /// `to.addAll(of)`, for the `_GrowableList` `to` and another core list: room, then the
    /// elements, and the length last. `false`, with nothing changed, if the heap has no
    /// room for them. May collect.
    pub fn list_append(&mut self, to: Ref, of: Ref) -> bool {
        self.list_insert(to, self.raw_list(to).len, of)
    }

    /// `to.insertAll(index, of)`, as [`Self::list_append`], for an `index` inside `to`.
    #[allow(unsafe_code)]
    pub fn list_insert(&mut self, to: Ref, index: usize, of: Ref) -> bool {
        assert!(
            of != to && self.list_cid(to) == cid::GROWABLE_LIST,
            "runtime bug: a list inserted in itself, or in a fixed one"
        );
        let n = self.raw_list(of).len;
        if n == 0 {
            return true;
        }
        if !self.list_make_room(to, n) {
            return false;
        }
        let len = self.raw_list(to).len;
        assert!(index <= len, "runtime bug: insertion outside the list");
        self.list_make_fit(of, 0, to, n);
        if index < len {
            self.list_copy_fitting(to, index, to, index + n, len - index);
        }
        self.list_copy_fitting(of, 0, to, index, n);
        // SAFETY: field 0 of the live `to`, which is not a reference.
        unsafe { *self.raw_list(to).length = (len + n) as i64 };
        true
    }

    /// A new list of class `cid` (`_GrowableList` or a fixed one) and shape `e`, with
    /// the elements `[from, from + n)` of `of`, which the caller keeps rooted. May
    /// collect.
    #[allow(unsafe_code)]
    pub fn list_of_range(&mut self, of: Ref, from: usize, n: usize, cid: i32, e: Element) -> Ref {
        let len = self.raw_list(of).len;
        assert!(
            n <= len && from <= len - n,
            "runtime bug: copy outside the list"
        );
        let h = if cid == cid::GROWABLE_LIST {
            self.new_growable(n, n, e)
        } else {
            self.new_list(cid, n, e)
        };
        if n == 0 {
            return h;
        }
        let (source, target) = (self.raw_list(of), self.raw_list(h));
        // SAFETY: a block just made.
        let state = unsafe { (*target.storage).state };
        // Straight into a young list: no write barrier, and under ARC no reference
        // to count.
        if source.shape == e
            && (e != Element::General || self.arc.as_ref().is_none())
            && !matches!(state, layout::state::OLD | layout::state::REMEMBERED)
        {
            // SAFETY: both ranges were checked, in two storages (one was just made);
            // nothing allocates nor collects between the pointers and the copy.
            unsafe {
                std::ptr::copy_nonoverlapping(source.elements.add(from), target.elements, n);
            }
        } else {
            self.list_with_roots(&[of, h], |heap| heap.list_copy(of, from, h, 0, n));
        }
        h
    }

    /// A new `_List` with the elements of `h` (in the same shape). May collect.
    pub fn fixed_list_of(&mut self, h: Ref) -> Ref {
        self.list_copy_of(h, cid::LIST)
    }

    /// A new `_ImmutableList` with the elements of `h` (in the same shape). May
    /// collect.
    pub fn unmodifiable_list_of(&mut self, h: Ref) -> Ref {
        self.list_copy_of(h, cid::IMMUTABLE_LIST)
    }

    /// A general `_List`/`_ImmutableList` (`cid`) with the `Ref`s of `value_list`
    /// (the lists the runtime builds: arguments, results, literals). The `Ref`s must
    /// stay alive until the allocation (the caller roots them, if needed).
    pub fn ref_list(&mut self, cid: i32, value_list: &[Ref]) -> Ref {
        let h = self.new_list(cid, value_list.len(), Element::General);
        // Freshly allocated, young: no barrier.
        self.words_mut(h)[1..1 + value_list.len()].copy_from_slice(value_list);
        h
    }

    /// Writes `v` into every element of `h` (`List.filled`): a normal write into
    /// the first (the box, if the general shape requires it, or the decompaction, if
    /// the compact one does not hold `v`), and the same words into the others — the
    /// same object in every position, as in the VM. May collect.
    pub fn list_fill(&mut self, h: Ref, v: Value) {
        self.list_fill_range(h, 0..self.list_len(h), v);
    }

    /// [`Self::list_fill`] of the positions `range`, which are inside the list.
    pub fn list_fill_range(&mut self, h: Ref, range: std::ops::Range<usize>, v: Value) {
        assert!(
            range.end <= self.list_len(h),
            "runtime bug: fill outside the list"
        );
        let end = range.end;
        if range.is_empty() {
            return;
        }
        self.list_set(h, range.start, v);
        let a = self.list_data(h);
        let w = self.words(a)[1 + range.start];
        if self.list_shape(h) == Element::General {
            // The same object in every position, a few at a time.
            let same = [w; 32];
            for start in range.step_by(same.len()) {
                let k = same.len().min(end - start);
                self.write_refs(a, 1 + start, &same[..k]);
            }
        } else {
            self.words_mut(a)[1 + range.start..1 + range.end].fill(w);
        }
    }

    // ── Helpers ──────────────────────────────────────────────────────────────

    /// The cid of a core list; panics (N4) if `h` is not one.
    fn list_cid(&self, h: Ref) -> i32 {
        let c = self.class(h);
        assert!(
            cid::is_list(c),
            "runtime bug: core list expected (cid {c}, handle {h})"
        );
        c
    }

    /// Field `i` (0 length, 1 storage) of a `_GrowableList`.
    fn list_growable_field(&self, h: Ref, i: usize) -> i64 {
        self.object(h)
            .expect("_GrowableList is an INSTANCIA")
            .field(i)
            .0
    }

    /// `f` with owning copies of `hs` in a temporary runtime frame. Null and `Smi`
    /// do not count RC. The result must be published with no collection between the
    /// closing of this frame and the caller's write of the reference.
    pub(crate) fn list_with_roots<R>(&mut self, hs: &[Ref], f: impl FnOnce(&mut Heap) -> R) -> R {
        let frame = self.push_owning_frame(hs.len());
        for (i, &x) in hs.iter().enumerate() {
            self.set_root(frame, i, x);
        }
        let r = f(self);
        self.pop_frame(frame);
        r
    }

    /// Writes `v` into element `i` of `h`'s storage (the length was already checked
    /// by the caller).
    fn list_write_to_storage(&mut self, h: Ref, i: usize, v: Value) {
        let a = self.list_data(h);
        let shape = Element::from_flags(self.header(a).flags);
        if shape == Element::General {
            let r = match v {
                Value::Ref(r) => r,
                // The box may collect: `h` stays rooted (the storage is read again
                // afterwards).
                other_one => self.list_with_roots(&[h], |heap| heap.to_ref(other_one)),
            };
            let a = self.list_data(h);
            self.write_ref(a, 1 + i, r);
            return;
        }
        // Compact shape: the unboxed value, if it fits.
        let v = match v {
            Value::Ref(r) => self.value(r),
            other_one => other_one,
        };
        if let Some(bits) = shape.bits_of(v) {
            self.words_mut(a)[1 + i] = bits;
            return;
        }
        if v == Value::Ref(0) && self.metadata(h) != 0 {
            // Clearing a cut position of a list of non-nullable scalar `E` (the
            // shrinking `length =`): zero, without decompacting.
            self.words_mut(a)[1 + i] = 0;
            return;
        }
        let r = match v {
            Value::Ref(r) => r,
            other_one => self.list_with_roots(&[h], |heap| heap.to_ref(other_one)),
        };
        self.list_with_roots(&[h, r], |heap| heap.list_decompact(h));
        let a = self.list_data(h);
        self.write_ref(a, 1 + i, r);
    }

    /// Moves the storage of `h` to the general shape, with the boxes of the
    /// elements up to the length (§2.16). In a `_GrowableList`, a new general
    /// storage (the old one may be shared); in a `_List`/`_ImmutableList`, a
    /// temporary general list with the boxes, copied into `h`'s body after swapping
    /// `flags` — with no allocation between the two things. May collect.
    fn list_decompact(&mut self, h: Ref) {
        let shape = self.list_shape(h);
        if shape == Element::General {
            return;
        }
        let n = self.list_len(h);
        let growable = self.list_cid(h) == cid::GROWABLE_LIST;
        let size = if growable { self.list_capacity(h) } else { n };
        let general = self.list_with_roots(&[h], |heap| {
            heap.new_list(cid::LIST, size, Element::General)
        });
        self.list_with_roots(&[h, general], |heap| {
            for i in 0..n {
                let bits = heap.words(heap.list_data(h))[1 + i];
                let r = heap.to_ref(shape.value_of(bits));
                // `general` may have aged in a collection caused by the next box.
                heap.write_ref(general, 1 + i, r);
            }
        });
        if growable {
            self.list_set_data(h, general);
            return;
        }
        // From here to the end, no allocation: the body of `h` changes format.
        let refs: Vec<i64> = self.words(general)[1..1 + n].to_vec();
        self.set_flags(h, flags::FORMAT | flags::ELEMENT, Element::General.flags());
        self.write_refs(h, 1, &refs);
    }

    /// Moves the general storage of `h` to the compact shape `e`, in place, if every
    /// element up to the length fits in it (null counts as zero). Does not allocate.
    fn list_compact(&mut self, h: Ref, e: Element) {
        debug_assert!(e != Element::General && self.list_shape(h) == Element::General);
        let n = self.list_len(h);
        let a = self.list_data(h);
        let cap = self.words(a)[0] as usize;
        let mut bits = Vec::with_capacity(cap);
        for &r in &self.words(a)[1..1 + cap] {
            if r == 0 {
                bits.push(0);
                continue;
            }
            match e.bits_of(self.value(r)) {
                Some(b) => bits.push(b),
                // An element within the length that does not fit: it stays general.
                // Beyond it (the rest of the capacity), the value is not observable
                // and becomes zero.
                None if bits.len() < n => return,
                None => bits.push(0),
            }
        }
        self.set_flags(a, flags::FORMAT | flags::ELEMENT, e.flags());
        self.words_mut(a)[1..1 + cap].copy_from_slice(&bits);
    }

    /// The copy of `h` into a new fixed list (`cid`), in the same shape. May collect.
    fn list_copy_of(&mut self, h: Ref, cid: i32) -> Ref {
        let n = self.list_len(h);
        let shape = self.list_shape(h);
        let new = self.list_with_roots(&[h], |heap| heap.new_list(cid, n, shape));
        let a = self.list_data(h);
        let source: Vec<i64> = self.words(a)[1..1 + n].to_vec();
        // Freshly allocated, young: no barrier.
        self.words_mut(new)[1..1 + n].copy_from_slice(&source);
        new
    }
}

#[cfg(test)]
mod tests_lists {
    use super::*;

    /// A list of `shape` with `n` elements, element `i` being the number `first + i`:
    /// the `int`s are boxed in the general shape, and every third one is too large for a
    /// `Smi`.
    fn numbers(heap: &mut Heap, n: usize, first: i64, shape: Element) -> Ref {
        let list = heap.new_growable(n, n, shape);
        let roots = heap.push_owning_frame(1);
        heap.set_root(roots, 0, list);
        for i in 0..n {
            heap.list_set(list, i, number(first + i as i64, shape));
        }
        heap.pop_frame(roots);
        list
    }

    fn number(x: i64, shape: Element) -> Value {
        match shape {
            Element::Double => Value::Double(x as f64 + 0.5),
            Element::Bool => Value::Bool(x % 2 == 0),
            _ if x % 3 == 0 => Value::Int(i64::MAX - x),
            _ => Value::Int(x),
        }
    }

    fn all(heap: &Heap, list: Ref) -> Vec<Value> {
        let value = |i| match heap.list_get(list, i) {
            Value::Ref(r) if r != 0 => heap.value(r),
            v => v,
        };
        (0..heap.list_len(list)).map(value).collect()
    }

    /// `n` copies of `first`, `first + 1`, … as [`numbers`] makes them.
    fn expected(n: usize, first: i64, shape: Element) -> Vec<Value> {
        (0..n).map(|i| number(first + i as i64, shape)).collect()
    }

    #[test]
    fn lists_join_in_every_pair_of_shapes_with_the_old_one_and_the_new_one_young() {
        let shapes = [Element::General, Element::Int, Element::Double, Element::Bool];
        for (arc, stress) in [(false, false), (false, true), (true, false), (true, true)] {
            for (a, b) in shapes.iter().flat_map(|a| shapes.iter().map(move |b| (*a, *b))) {
                for (len, n) in [(0, 3), (3, 0), (1, 1), (5, 40), (40, 5), (30, 700)] {
                    if stress && n + len > 50 {
                        continue;
                    }
                    for index in [0, len / 2, len] {
                        let mut heap = Heap::new(stress);
                        if arc {
                            heap.enable_arc();
                        }
                        let roots = heap.push_owning_frame(2);
                        let to = numbers(&mut heap, len, 0, a);
                        heap.set_root(roots, 0, to);
                        // `to` is old, `of` is not.
                        heap.collect();
                        heap.collect();
                        let of = numbers(&mut heap, n, 100, b);
                        heap.set_root(roots, 1, of);
                        assert!(heap.list_insert(to, index, of));
                        let mut want = expected(len, 0, a);
                        want.splice(index..index, expected(n, 100, b));
                        assert_eq!(all(&heap, to), want);
                        assert_eq!(all(&heap, of), expected(n, 100, b));
                        // The new elements live by the barrier, or by their counts.
                        heap.set_root(roots, 1, 0);
                        heap.collect();
                        heap.collect();
                        assert_eq!(all(&heap, to), want);
                        // A list only leaves its shape for an element that it cannot hold.
                        if n > 0 && a != b && a != Element::General && b != Element::General {
                            assert_eq!(heap.list_shape(to), Element::General);
                        }
                        heap.pop_frame(roots);
                    }
                }
            }
        }
    }

    #[test]
    fn the_boxes_of_a_long_list_outlive_the_collections_of_the_copy_that_makes_them() {
        // More elements than a page of the space holds, with a collection at each box.
        const N: usize = layout::PAGE / 8 + 900;
        for (arc, shape) in [
            (false, Element::Int),
            (false, Element::Double),
            (true, Element::Int),
            (true, Element::Double),
        ] {
            let mut heap = Heap::new(true);
            if arc {
                heap.enable_arc();
            }
            let roots = heap.push_owning_frame(2);
            let to = numbers(&mut heap, 7, 0, Element::General);
            heap.set_root(roots, 0, to);
            let of = numbers(&mut heap, N, 100, shape);
            heap.set_root(roots, 1, of);
            assert!(heap.list_insert(to, 3, of));
            heap.set_root(roots, 1, 0);
            heap.collect();
            heap.collect();
            let mut want = expected(7, 0, Element::General);
            want.splice(3..3, expected(N, 100, shape));
            assert!(all(&heap, to) == want);
            heap.pop_frame(roots);
        }
    }

    #[test]
    fn a_list_copied_over_itself_has_the_elements_from_before() {
        for (arc, shape) in [Element::General, Element::Int, Element::Double]
            .iter()
            .flat_map(|s| [(false, *s), (true, *s)])
        {
            for n in [4, 9, 700] {
                for (from, to, count) in [(0, 1, n - 1), (1, 0, n - 1), (0, 2, n / 2), (2, 2, 1)] {
                    let mut heap = Heap::new(false);
                    if arc {
                        heap.enable_arc();
                    }
                    let roots = heap.push_owning_frame(1);
                    let list = numbers(&mut heap, n, 0, shape);
                    heap.set_root(roots, 0, list);
                    heap.collect();
                    heap.collect();
                    heap.list_copy(list, from, list, to, count);
                    let mut want = expected(n, 0, shape);
                    want.copy_within(from..from + count, to);
                    assert_eq!(all(&heap, list), want);
                    heap.collect();
                    heap.collect();
                    assert_eq!(all(&heap, list), want);
                    heap.pop_frame(roots);
                }
            }
        }
    }

    #[test]
    fn a_position_that_nobody_wrote_is_zero_in_the_compact_shape_of_a_typed_list() {
        let mut heap = Heap::new(true);
        let roots = heap.push_owning_frame(2);
        let of = heap.new_growable(3, 3, Element::General);
        heap.set_root(roots, 0, of);
        heap.list_set(of, 1, Value::Int(7));
        for typed in [true, false] {
            let to = heap.new_growable(0, 0, Element::Int);
            heap.set_root(roots, 1, to);
            heap.set_metadata(to, i64::from(typed));
            assert!(heap.list_append(to, of));
            let (shape, empty) = if typed {
                (Element::Int, Value::Int(0))
            } else {
                (Element::General, Value::Ref(0))
            };
            assert_eq!(heap.list_shape(to), shape);
            assert_eq!(all(&heap, to), [empty, Value::Int(7), empty]);
        }
        heap.pop_frame(roots);
    }

    #[test]
    fn a_copy_of_a_range_has_its_elements_in_the_shape_asked_and_outlives_the_source() {
        for arc in [false, true] {
            for n in [0, 1, 3, 15, 16, 40, 5000] {
                for (of, to) in [
                    (Element::Int, Element::Int),
                    (Element::Int, Element::General),
                    (Element::General, Element::General),
                ] {
                    for class in [cid::GROWABLE_LIST, cid::LIST] {
                        let mut heap = Heap::new(true);
                        if arc {
                            heap.enable_arc();
                        }
                        let roots = heap.push_owning_frame(2);
                        let source = heap.new_growable(n + 3, n + 7, of);
                        heap.set_root(roots, 0, source);
                        for i in 0..n + 3 {
                            let v = if of == Element::Int {
                                Value::Int(i64::MAX - i as i64)
                            } else {
                                Value::Ref(heap.allocate_str(&format!("text {i}")))
                            };
                            heap.list_set(source, i, v);
                        }
                        let copy = heap.list_of_range(source, 2, n, class, to);
                        heap.set_root(roots, 1, copy);
                        heap.set_root(roots, 0, 0);
                        heap.collect();
                        heap.collect();
                        assert_eq!((heap.class(copy), heap.list_len(copy)), (class, n));
                        assert_eq!(heap.list_shape(copy), to);
                        for i in 0..n {
                            let v = heap.list_get_ref(copy, i);
                            if of == Element::Int {
                                assert_eq!(heap.int_of(v), Some(i64::MAX - 2 - i as i64));
                            } else {
                                let text = heap.text(v).unwrap().to_dart_string();
                                assert_eq!(text, format!("text {}", i + 2));
                            }
                        }
                        heap.pop_frame(roots);
                    }
                }
            }
        }
    }

    #[test]
    fn reserve_preserves_shared_reference_edges_and_old_storage() {
        for arc in [false, true] {
            let mut heap = Heap::new(true);
            if arc {
                heap.enable_arc();
            }
            let roots = heap.push_owning_frame(3);
            let list = heap.new_growable(257, 259, Element::General);
            heap.set_root(roots, 0, list);
            let child = heap.allocate_str("repeated element owned by both storages");
            heap.set_root(roots, 1, child);
            let metadata = 37;
            heap.set_metadata(list, metadata);
            let expected: Vec<_> = (0..257)
                .map(|i| match i % 3 {
                    0 => child,
                    1 => 0,
                    _ => layout::smi::of(i as i64).unwrap(),
                })
                .collect();
            for (i, &value) in expected.iter().enumerate() {
                heap.list_set(list, i, Value::Ref(value));
            }
            let old = heap.list_data(list);
            heap.set_root(roots, 2, old);
            heap.set_root(roots, 1, 0);
            heap.collect();
            heap.list_reserve(list, 777);
            let new = heap.list_data(list);
            assert_ne!(old, new);
            heap.collect();
            assert_eq!(heap.list_len(list), 257);
            assert_eq!(heap.list_capacity(list), 777);
            assert_eq!(heap.list_shape(list), Element::General);
            assert_eq!(heap.metadata(list), metadata);
            assert_eq!(&heap.words(old)[1..258], expected.as_slice());
            assert_eq!(&heap.words(new)[1..258], expected.as_slice());
            assert!(heap.words(new)[258..778].iter().all(|&v| v == 0));
            assert!(heap.is_live_object(child));

            for i in 0..257 {
                heap.list_set(list, i, Value::Ref(0));
            }
            heap.collect();
            assert!(
                heap.is_live_object(child),
                "old storage must still own every occurrence"
            );
            heap.write_refs(old, 1, &[0; 257]);
            heap.collect();
            assert!(
                !heap.is_live_object(child),
                "last storage edges must be released"
            );
            heap.pop_frame(roots);
            heap.collect();
            assert!(!heap.is_live_object(list));
            assert!(!heap.is_live_object(old));
            assert!(!heap.is_live_object(new));
        }
    }

    #[test]
    fn reserve_preserves_compact_bits_zero_tail_and_noop_storage() {
        for arc in [false, true] {
            for (shape, bits) in [
                (Element::Int, vec![i64::MIN, -1, 0, i64::MAX]),
                (
                    Element::Double,
                    vec![
                        0x7ff8_1234_5678_9abc,
                        0xfff0_0000_0000_0001_u64 as i64,
                        i64::MIN,
                        0,
                    ],
                ),
                (Element::Bool, vec![1, 0, 1, 0]),
            ] {
                let mut heap = Heap::new(true);
                if arc {
                    heap.enable_arc();
                }
                let roots = heap.push_owning_frame(2);
                let list = heap.new_growable(bits.len(), bits.len() + 1, shape);
                heap.set_root(roots, 0, list);
                let old = heap.list_data(list);
                heap.set_root(roots, 1, old);
                heap.words_mut(old)[1..1 + bits.len()].copy_from_slice(&bits);
                heap.collect();
                heap.list_reserve(list, 0);
                heap.list_reserve(list, bits.len() + 1);
                assert_eq!(heap.list_data(list), old);
                heap.list_reserve(list, 513);
                heap.collect();
                let new = heap.list_data(list);
                assert_ne!(new, old);
                assert_eq!(heap.list_len(list), bits.len());
                assert_eq!(heap.list_shape(list), shape);
                assert_eq!(&heap.words(old)[1..1 + bits.len()], bits.as_slice());
                assert_eq!(&heap.words(new)[1..1 + bits.len()], bits.as_slice());
                assert!(heap.words(new)[1 + bits.len()..514].iter().all(|&v| v == 0));
                heap.pop_frame(roots);
                heap.collect();
                assert!(!heap.is_live_object(list));
                assert!(!heap.is_live_object(old));
                assert!(!heap.is_live_object(new));
            }
        }
    }

    #[test]
    fn reserve_empty_storage_preserves_shape_and_rejects_invalid_length() {
        for shape in [
            Element::General,
            Element::Int,
            Element::Double,
            Element::Bool,
        ] {
            let mut heap = Heap::new(true);
            let roots = heap.push_owning_frame(1);
            let list = heap.new_growable(0, 0, shape);
            heap.set_root(roots, 0, list);
            heap.list_reserve(list, 3);
            assert_eq!(heap.list_len(list), 0);
            assert_eq!(heap.list_shape(list), shape);
            assert_eq!(&heap.words(heap.list_data(list))[1..4], &[0; 3]);
            // Malformed callers must fail the checked source range before copying.
            heap.set_field(list, 0, 4, false);
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    || heap.list_reserve(list, 5)
                ))
                .is_err()
            );
        }
    }

    #[test]
    fn lists_flags_and_codes_round_trip() {
        for e in [
            Element::General,
            Element::Int,
            Element::Double,
            Element::Bool,
        ] {
            assert_eq!(Element::from_flags(e.flags()), e);
            assert_eq!(Element::from_flags(e.flags() | flags::CARDS), e);
            assert_eq!(Element::from_code(e.code()), Some(e));
        }
        assert_eq!(Element::from_code(4), None);
        // `@df.list_shape` compares `flags & 0x66` with these values.
        assert_eq!(Element::Int.flags(), 0x22);
        assert_eq!(Element::Double.flags(), 0x42);
        assert_eq!(Element::Bool.flags(), 0x62);
        assert_eq!(Element::General.flags(), 0x04);
    }

    #[test]
    fn lists_bits_of_each_shape() {
        assert_eq!(Element::Int.bits_of(Value::Int(-3)), Some(-3));
        assert_eq!(
            Element::Double.bits_of(Value::Double(1.5)),
            Some(1.5f64.to_bits() as i64)
        );
        assert_eq!(Element::Bool.bits_of(Value::Bool(true)), Some(1));
        assert_eq!(Element::Int.bits_of(Value::Double(1.0)), None);
        assert_eq!(Element::Int.bits_of(Value::Ref(0)), None);
        assert_eq!(
            Element::Double.value_of(2.5f64.to_bits() as i64),
            Value::Double(2.5)
        );
        assert_eq!(Element::Bool.value_of(0), Value::Bool(false));
    }
}
