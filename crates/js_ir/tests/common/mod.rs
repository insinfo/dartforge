//! A program over the real SDK, with its outline types and its classes.

use dartforge_elements::load::load_lenient;
use dartforge_elements::model::{ClassId, Program};
use dartforge_elements::sdk::SdkLayout;
use dartforge_intern::Interner;
use dartforge_js_ir::value::{Classes, RuntimeClasses};
use dartforge_types::table::{CoreTypes, TypeId, TypeTable};
use dartforge_types::{OutlineTypes, resolve_outline};
use rustc_hash::FxHashSet;

pub struct World {
    pub program: Program,
    pub interner: Interner,
    pub table: TypeTable,
    pub core: CoreTypes,
    pub outline: OutlineTypes,
}

/// `None` without an SDK in the environment.
pub fn world(source: &str) -> Option<World> {
    let layout = SdkLayout::load(&SdkLayout::discover()?, "dartdevc").ok()?;
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("main.dart");
    std::fs::write(&entry, source).unwrap();
    let mut interner = Interner::new();
    let (program, _) = load_lenient(&entry, &layout, None, &mut interner);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &interner);
    let (outline, _) = resolve_outline(&program, &interner, &mut table, &core);
    Some(World {
        program,
        interner,
        table,
        core,
        outline,
    })
}

impl World {
    pub fn find(&self, name: &str) -> Option<ClassId> {
        let s = self.interner.lookup(name)?;
        let i = self.program.classes.iter().position(|c| c.name == s)?;
        Some(ClassId(i as u32))
    }
    pub fn class(&self, name: &str) -> ClassId {
        self.find(name).unwrap_or_else(|| panic!("no class {name}"))
    }
    /// The classes named by `interop` are `@JS()` ones.
    pub fn classes(&self, instantiated: &[&str], interop: &[&str]) -> Classes {
        let interop: FxHashSet<ClassId> = interop.iter().map(|n| self.class(n)).collect();
        let runtime = RuntimeClasses::find(&self.program, &self.interner, interop).unwrap();
        let live: FxHashSet<ClassId> = instantiated.iter().map(|n| self.class(n)).collect();
        Classes::new(&self.program, &runtime, &|c| live.contains(&c))
    }
    /// The declared type of the top-level variable `name`.
    pub fn variable(&self, name: &str) -> TypeId {
        let s = self.interner.lookup(name).unwrap();
        let entry = self.program.entry.unwrap();
        let i = (0..self.program.variables.len())
            .find(|&i| {
                let v = &self.program.variables[i];
                v.name == s && v.library == entry
            })
            .unwrap_or_else(|| panic!("no variable {name}"));
        self.outline.variables[i].declared_type.unwrap()
    }
    pub fn representation(&self, c: ClassId) -> Option<TypeId> {
        let v = self.program.class(c).representation?;
        self.outline.variables[v.0 as usize].declared_type
    }
}
