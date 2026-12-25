//! Proof only: N calls of the FFI layout phase after one front end, for cachegrind.
use dartforge_elements::{load::load_lenient, sdk::SdkLayout};
use dartforge_intern::Interner;
use dartforge_types::phase_ffi::layout_annotations;
use dartforge_types::{CoreTypes, TypeTable, infer_library_bodies_with_locals, resolve_outline};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sdk = SdkLayout::load(&SdkLayout::discover().unwrap(), "vm").unwrap();
    let mut names = Interner::new();
    let (program, _) = load_lenient(std::path::Path::new(&args[1]), &sdk, None, &mut names);
    let mut table = TypeTable::new();
    let core = CoreTypes::init(&mut table, &program, &names);
    let (mut outline, _) = resolve_outline(&program, &names, &mut table, &core);
    let entry = program.entry.unwrap();
    let (bodies, _) = infer_library_bodies_with_locals(&program, &names, &mut table, &core, &mut outline, &[entry]);
    let set = [entry].into_iter().collect();
    for _ in 0..args[2].parse::<u32>().unwrap() {
        std::hint::black_box(layout_annotations(&program, &names, &mut table, &core, &outline, &bodies, &set, &[entry]));
    }
    println!("classes {} variables {}", program.classes.len(), program.variables.len());
}
