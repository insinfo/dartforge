use super::*;
use crate::linker_windows as windows;

#[test]
fn symbolic_traces_keep_an_address_for_each_function() {
    const CHILD: &str = "DARTFORGE_TEST_ICF_CHILD";
    if std::env::var_os(CHILD).is_none() {
        // The mode and the cache are read once per process.
        let dir = tempfile::tempdir().unwrap();
        for mode in ["none", "symbolic"] {
            let status = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "linker::icf_tests::symbolic_traces_keep_an_address_for_each_function",
                ])
                .env(CHILD, "1")
                .env("DARTFORGE_NATIVE_CACHE", dir.path())
                .env("DARTFORGE_CACHE_OBJ", "1")
                .env_remove("DARTFORGE_NO_THINLTO_CACHE")
                .env("DARTFORGE_STACK_TRACE", mode)
                .env("DARTFORGE_ICF", "all")
                .env_remove("DARTFORGE_ROOTS")
                .status()
                .unwrap();
            assert!(status.success());
        }
        return;
    }
    let symbolic = std::env::var("DARTFORGE_STACK_TRACE").unwrap() == "symbolic";
    let linux = SysrootLinux {
        files: sysroot_files().into_iter().map(PathBuf::from).collect(),
    };
    let win = windows::SysrootWindows::from_dir(PathBuf::from("sysroot"));
    for prune in [false, true] {
        let cmd = statement_with_relr(
            Path::new("ld.lld"),
            &linux,
            &Linkage {
                product: Product::Executable,
                entries: vec![],
                origin_rpath: false,
                lto: false,
                cpu: None,
                prune,
                keep_debug_info: false,
                exit: Path::new("app"),
            },
            false,
        )
        .unwrap();
        let args = windows::arguments(
            &win,
            &windows::Linkage {
                product: windows::Product::Executable {
                    subsystem: windows::Subsystem::Console,
                },
                entries: vec![],
                lto: false,
                cpu: None,
                prune,
                debug_info: false,
                exit: Path::new("app.exe"),
            },
        );
        let fold = prune && !symbolic;
        assert_eq!(cmd.get_args().any(|a| a == "--gc-sections"), prune);
        assert_eq!(cmd.get_args().any(|a| a == "--icf=safe"), fold);
        assert_eq!(args.contains(&"/opt:safeicf".into()), fold);
        assert_eq!(args.contains(&"/opt:noicf".into()), !fold);
    }
    // The table of the functions needs addresses that no other image replaces.
    let dir = tempfile::tempdir().unwrap();
    let shared = statement_with_relr(
        Path::new("ld.lld"),
        &linux,
        &Linkage {
            product: Product::Shared {
                soname: "sdk.so",
                exported: &[],
            },
            entries: vec![],
            origin_rpath: false,
            lto: false,
            cpu: None,
            prune: false,
            keep_debug_info: false,
            exit: &dir.path().join("sdk.so"),
        },
        false,
    )
    .unwrap();
    assert_eq!(
        shared.get_args().any(|a| a == "-Bsymbolic-functions"),
        symbolic
    );
    assert_eq!(
        crate::linker_macos::icf_mode(),
        (!symbolic).then_some("all")
    );
    let cache = crate::driver::thinlto_cache().unwrap();
    assert!(cache.ends_with(if symbolic {
        "thinlto/symbolic"
    } else {
        "thinlto"
    }));
}
