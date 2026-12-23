//! `universe/side_effects.dart`: what an operation may write and what it reads,
//! by the three places a value can live in. A value read from one place stays
//! valid until an operation that changes it.

/// `SideEffects`: three bits of changes and, above them, three of dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SideEffects(u8);

/// Elements of lists and typed arrays (`index_`).
pub const INDEX: u8 = 1;
/// Fields of objects.
pub const INSTANCE: u8 = 1 << 1;
/// Static fields and top-level variables.
pub const STATIC: u8 = 1 << 2;
const ALL: u8 = INDEX | INSTANCE | STATIC;
const DEPENDS: u32 = 3;

impl SideEffects {
    /// Reads and writes nothing.
    pub const EMPTY: SideEffects = SideEffects(0);
    /// May read and write anything: what is not known.
    pub const ALL: SideEffects = SideEffects(ALL | ALL << DEPENDS);

    pub const fn reads(places: u8) -> SideEffects {
        SideEffects(places << DEPENDS)
    }
    pub const fn writes(places: u8) -> SideEffects {
        SideEffects(places)
    }
    /// The places changed.
    pub fn changes(self) -> u8 {
        self.0 & ALL
    }
    /// The places read.
    pub fn depends(self) -> u8 {
        self.0 >> DEPENDS
    }
    pub fn has_side_effects(self) -> bool {
        self.changes() != 0
    }
    pub fn depends_on_something(self) -> bool {
        self.depends() != 0
    }
    /// Reads a place `changes` writes.
    pub fn depends_on(self, changes: u8) -> bool {
        self.depends() & changes != 0
    }
    #[must_use]
    pub fn union(self, o: SideEffects) -> SideEffects {
        SideEffects(self.0 | o.0)
    }
    /// `restrictTo`.
    #[must_use]
    pub fn intersection(self, o: SideEffects) -> SideEffects {
        SideEffects(self.0 & o.0)
    }
    #[must_use]
    pub fn without_writes(self) -> SideEffects {
        SideEffects(self.0 & !ALL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_are_separate() {
        let read = SideEffects::reads(INSTANCE);
        assert!(!read.has_side_effects());
        assert!(read.depends_on(SideEffects::writes(INSTANCE).changes()));
        assert!(!read.depends_on(SideEffects::writes(INDEX | STATIC).changes()));
        assert_eq!(SideEffects::ALL.without_writes().changes(), 0);
        assert_eq!(SideEffects::ALL.without_writes().depends(), ALL);
        assert_eq!(read.union(SideEffects::ALL), SideEffects::ALL);
    }
}
