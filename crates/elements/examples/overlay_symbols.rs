//! What an overlay (`native_sdk/`) changes in the SDK it was written for, by
//! declaration, and what a later SDK did to the same ones: the start of a
//! `versions` section of its `libraries.json`.
//!
//! `overlay_symbols <old lib> <new lib> <overlay dir> <target>` prints, for each
//! replaced file, the declarations of the overlay to take and to remove; `!`
//! marks the ones the new SDK changed too, which must be read again.

use dartforge_elements::sdk::SdkVersion;
use dartforge_elements::sdk_symbols::declaration_texts;
use dartforge_frontend::LibraryFeatures;
use std::path::Path;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [old, new, overlay, target] = args.as_slice() else {
        return Err("usage: overlay_symbols <old lib> <new lib> <overlay dir> <target>".into());
    };
    let overlay = Path::new(overlay);
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let json: serde_json::Value =
        serde_json::from_str(&read(&overlay.join("libraries.json"))?).map_err(|e| e.to_string())?;
    let features = |lib: &str| {
        SdkVersion::of_lib(Path::new(lib)).map_or(LibraryFeatures::floor(), |v| {
            LibraryFeatures::new(v.language, &[])
        })
    };
    let swaps = json[target]["replaces"]
        .as_object()
        .ok_or("no such target")?;
    for (file, ours) in swaps {
        let ours = ours.as_str().ok_or("not a file")?;
        let new_file = Path::new(new).join(file);
        if !new_file.is_file() {
            println!("== {file}: not in the new SDK");
            continue;
        }
        let texts = |p: &Path, f| {
            declaration_texts(&read(p)?, f).map_err(|e| format!("{}: {e}", p.display()))
        };
        let before = texts(&Path::new(old).join(file), features(old))?;
        let after = texts(&new_file, features(new))?;
        let mine = texts(&overlay.join(ours), features(old))?;
        println!("== {file} <- {ours}");
        for (name, text) in &mine {
            if before.get(name) != Some(text) {
                let mark = if before.get(name) != after.get(name) {
                    "!"
                } else {
                    " "
                };
                let kind = if before.contains_key(name) {
                    "take"
                } else {
                    "add "
                };
                println!("  {kind} {mark} {name}");
            }
        }
        for name in before.keys().filter(|n| !mine.contains_key(*n)) {
            let mark = if before.get(name) != after.get(name) {
                "!"
            } else {
                " "
            };
            println!("  gone {mark} {name}");
        }
        for name in after.keys().filter(|n| !before.contains_key(*n)) {
            println!("  new    {name}");
        }
        for (name, text) in after.iter().filter(|(n, _)| mine.contains_key(*n)) {
            if before
                .get(name)
                .is_some_and(|b| b != text && mine.get(name) == Some(b))
            {
                println!("  sdk    {name}");
            }
        }
    }
    Ok(())
}
