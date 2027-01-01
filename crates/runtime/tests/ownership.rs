//! Every exported ABI, including target-specific entries, has a checked ARC contract.

// Includes the generator's rejections in the Cargo suite, without running its main.
#[allow(dead_code)]
#[path = "../build.rs"]
mod generator;

use dartforge_runtime::{
    effects::EFFECTS,
    ownership::{CONTRACTS, ParamMode, ResultMode},
    symbols::NAMES,
};

#[test]
fn owned_closure_keeps_context_cell_and_repeated_edges_until_drop() {
    use dartforge_runtime::{abi::*, layout::cid};
    extern "C" fn input(_: i64, _: *const i64, _: *const i64) -> i64 {
        0
    }
    extern "C" fn body(_: i64) -> i64 {
        7
    }
    std::thread::spawn(|| {
        dartforge_memory_arc_v1();
        for cycle in [false, true] {
            let value = dartforge_arc_box_int_owned_v1(i64::MAX);
            let cell = dartforge_arc_object_owned_v1(i64::from(cid::CELL), 1);
            dartforge_arc_write_field_ref_v1(cell, 0, value);
            dartforge_arc_release(value);
            let env = dartforge_arc_object_owned_v1(i64::from(cid::CONTEXT), 40);
            for i in [0, 39] {
                dartforge_arc_write_field_ref_v1(env, i, cell);
            }
            dartforge_arc_release(cell);
            let code = input as *const () as usize as i64;
            let typed_one = body as *const () as usize as i64;
            let closure = dartforge_arc_closure_owned_v1(code, env, typed_one, 7);
            assert_eq!(dartforge_arc_observe_heap_v1(env), 3);
            dartforge_arc_release(env);
            if cycle {
                dartforge_arc_write_field_ref_v1(env, 38, closure);
            }
            dartforge_arc_collect();
            assert_eq!(dartforge_arc_observe_heap_v1(closure), 3);
            for h in [env, cell, value] {
                assert_eq!(dartforge_arc_observe_heap_v1(h), 1);
            }
            assert_eq!(dartforge_closure_code(closure), code);
            assert_eq!(dartforge_closure_typed(closure, 7), typed_one);
            assert_eq!(dartforge_arc_closure_context_v1(closure), env);
            assert_eq!(dartforge_arc_env_ref_v1(env, 39), cell);
            assert_eq!(
                dartforge_unbox_int(dartforge_arc_read_field_ref_v1(cell, 0)),
                i64::MAX
            );
            dartforge_arc_release(closure);
            dartforge_arc_collect();
            for h in [closure, env, cell, value] {
                assert_eq!(dartforge_arc_observe_heap_v1(h), 0);
            }
        }
    })
    .join()
    .unwrap();
}

#[test]
fn borrowed_context_needs_owner_after_closure_release() {
    use dartforge_runtime::abi::*;
    extern "C" fn input(_: i64, _: *const i64, _: *const i64) -> i64 {
        0
    }
    std::thread::spawn(|| {
        dartforge_memory_arc_v1();
        let child = dartforge_arc_box_int_owned_v1(i64::MAX);
        let closure =
            dartforge_arc_closure_owned_v1(input as *const () as usize as i64, child, 0, 0);
        dartforge_arc_release(child);
        let borrowed = dartforge_arc_closure_context_v1(closure);
        assert_eq!(borrowed, child);
        assert_eq!(dartforge_arc_observe_heap_v1(borrowed), 1);
        dartforge_arc_retain(borrowed);
        dartforge_arc_release(closure);
        dartforge_arc_collect();
        assert_eq!(dartforge_arc_observe_heap_v1(closure), 0);
        assert_eq!(dartforge_unbox_int(borrowed), i64::MAX);
        assert_eq!(dartforge_arc_observe_heap_v1(borrowed), 3);
        dartforge_arc_release(borrowed);
        dartforge_arc_collect();
        assert_eq!(dartforge_arc_observe_heap_v1(borrowed), 0);
        let canonical_one = dartforge_tearoff(123);
        assert_eq!(dartforge_arc_closure_context_v1(canonical_one), 0);
    })
    .join()
    .unwrap();
}

#[test]
fn nsm_publishes_error_until_clear_without_owner_in_caller() {
    use dartforge_runtime::abi::*;
    std::thread::spawn(|| {
        dartforge_memory_arc_v1();
        dartforge_nsm_call();
        assert_ne!(dartforge_exception_pending(), 0);
        let error = dartforge_exception_peek_ref();
        assert_ne!(error, 0);
        dartforge_arc_collect();
        assert_eq!(dartforge_exception_peek_ref(), error);
        assert_eq!(dartforge_arc_observe_heap_v1(error), 1);
        dartforge_exception_clear();
        dartforge_arc_collect();
        assert_eq!(dartforge_arc_observe_heap_v1(error), 0);
    })
    .join()
    .unwrap();
}

#[test]
fn every_runtime_export_has_an_explicit_contract() {
    use dartforge_runtime::ownership::contract;
    // EFFECTS covers the union of targets, NAMES the current build.
    assert_eq!(CONTRACTS.len(), EFFECTS.len());
    for name in NAMES {
        assert!(contract(name).is_ok(), "{name}");
    }
    // `collects` is conservative in these four: no path of their bodies allocates in
    // the heap or releases an object, so the borrows of the caller stay valid.
    let keep_borrows = [
        "dartforge_mark_constant",
        "dartforge_mark_permanent",
        "dartforge_print_handle",
        "dartforge_rti_tuple_join",
    ];
    for &(name, collects, throws, reenters) in EFFECTS {
        let c = contract(name).unwrap_or_else(|_| panic!("missing contract for {name}"));
        assert!(
            !collects || c.invalidates_borrows || keep_borrows.contains(&name),
            "{name}: may collect, but says that borrows stay valid"
        );
        assert_eq!(throws, c.may_fail, "{name}");
        assert_eq!(reenters, c.calls_dart, "{name}");
        assert!(!c.calls_dart || c.invalidates_borrows, "{name}");
    }
    assert!(contract("unknown_symbol").is_err());
    let check = contract("dartforge_native_DartForge_check_future_value").unwrap();
    assert_eq!(check.parameters, &[ParamMode::Borrow, ParamMode::Borrow]);
    assert_eq!(check.result, ResultMode::Void);
    assert!(!check.persistent_retention && check.may_fail && check.calls_dart);
    assert_eq!(
        contract("dartforge_native_Developer_inspect")
            .unwrap()
            .result,
        ResultMode::BorrowArg(0)
    );
    assert_eq!(
        contract("dartforge_native_String_charAt").unwrap().result,
        ResultMode::Unowned
    );
    for name in [
        "dartforge_typed_ptr",
        "dartforge_object_fields",
        "dartforge_closure_header",
        "dartforge_native_DartForge_js_typed_data_address",
    ] {
        assert_eq!(
            contract(name).unwrap().result,
            ResultMode::AddressOfArg,
            "{name}"
        );
    }
}

#[test]
fn arc_contracts_describe_transfers_and_invalidation() {
    let receive = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_global_receive_v1")
        .unwrap();
    assert_eq!(receive.parameters, &[ParamMode::Native, ParamMode::Consume]);
    assert!(receive.persistent_retention && receive.invalidates_borrows);
    let load = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_frame_load_v1")
        .unwrap();
    assert_eq!(load.result, ResultMode::Owned);
    let boxed = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_box_int_owned_v1")
        .unwrap();
    assert_eq!(boxed.parameters, &[ParamMode::Scalar]);
    assert_eq!(boxed.result, ResultMode::Owned);
    assert!(!boxed.may_fail && !boxed.persistent_retention);
    assert!(boxed.invalidates_borrows);
    assert!(EFFECTS.iter().find(|e| e.0 == boxed.name).unwrap().1);
    let instance = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_object_owned_v1")
        .unwrap();
    assert_eq!(instance.parameters, &[ParamMode::Native, ParamMode::Scalar]);
    assert_eq!(instance.result, ResultMode::Owned);
    assert!(instance.invalidates_borrows);
    assert!(!instance.may_fail && !instance.calls_dart && !instance.persistent_retention);
    assert!(EFFECTS.iter().find(|e| e.0 == instance.name).unwrap().1);
    let scalar = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_read_field_scalar_v1")
        .unwrap();
    assert_eq!(scalar.parameters, &[ParamMode::Borrow, ParamMode::Scalar]);
    assert_eq!(scalar.result, ResultMode::ScalarI64);
    assert!(
        !scalar.may_fail
            && !scalar.calls_dart
            && !scalar.persistent_retention
            && !scalar.invalidates_borrows
    );
    for (name, value, retention) in [
        (
            "dartforge_arc_write_field_scalar_v1",
            ParamMode::Scalar,
            false,
        ),
        ("dartforge_arc_write_field_ref_v1", ParamMode::Borrow, true),
    ] {
        let c = CONTRACTS.iter().find(|c| c.name == name).unwrap();
        assert_eq!(c.parameters, &[ParamMode::Borrow, ParamMode::Scalar, value]);
        assert_eq!(c.result, ResultMode::Void);
        assert_eq!(c.persistent_retention, retention);
        assert!(c.invalidates_borrows && !c.may_fail && !c.calls_dart);
        assert!(!EFFECTS.iter().find(|e| e.0 == name).unwrap().1);
    }
    let throw = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_throw_ref_v1")
        .unwrap();
    let ref_read = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_arc_read_field_ref_v1")
        .unwrap();
    assert_eq!(ref_read.parameters, &[ParamMode::Borrow, ParamMode::Scalar]);
    assert_eq!(ref_read.result, ResultMode::BorrowArg(0));
    assert!(
        !ref_read.may_fail
            && !ref_read.calls_dart
            && !ref_read.persistent_retention
            && !ref_read.invalidates_borrows
    );
    assert!(!EFFECTS.iter().find(|e| e.0 == ref_read.name).unwrap().1);
    assert_eq!(throw.parameters, &[ParamMode::Borrow]);
    assert_eq!(throw.result, ResultMode::Void);
    assert!(throw.may_fail && throw.persistent_retention && throw.invalidates_borrows);
    let clear = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_exception_clear")
        .unwrap();
    assert!(clear.parameters.is_empty());
    assert!(!clear.may_fail && !clear.persistent_retention);
    assert!(clear.invalidates_borrows);
    let field = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_native_DartForge_record_fieldAt")
        .unwrap();
    assert_eq!(field.result, ResultMode::BorrowArg(0));
    // Record reads: they neither allocate nor throw (lowering does not check).
    assert!(!field.may_fail);
    for name in [
        "dartforge_native_DartForge_record_numFields",
        "dartforge_native_DartForge_record_shape",
    ] {
        let c = CONTRACTS.iter().find(|c| c.name == name).unwrap();
        assert_eq!(c.parameters, &[ParamMode::Borrow]);
        assert_eq!(c.result, ResultMode::ScalarI64);
        assert!(!c.may_fail);
        assert!(!c.persistent_retention && !c.invalidates_borrows);
    }
    let print = CONTRACTS
        .iter()
        .find(|c| c.name == "dartforge_print_handle")
        .unwrap();
    assert_eq!(print.parameters, &[ParamMode::Borrow]);
    assert_eq!(print.result, ResultMode::Void);
    assert!(print.may_fail);
    assert!(!print.persistent_retention && !print.invalidates_borrows);
    assert_eq!(
        dartforge_runtime::ownership::contract("dartforge_allocate")
            .unwrap()
            .result,
        ResultMode::Unowned
    );
    for name in ["dartforge_gc_global_root", "dartforge_mark_constant"] {
        let c = CONTRACTS.iter().find(|c| c.name == name).unwrap();
        assert!(c.persistent_retention);
        assert!(!c.parameters.contains(&ParamMode::Consume));
    }
}

#[test]
fn copied_borrowed_capture_survives_env_and_preserves_pending() {
    use dartforge_runtime::{abi::*, layout::cid};
    std::thread::spawn(|| {
        dartforge_memory_arc_v1();
        let child = dartforge_arc_box_int_owned_v1(i64::MAX);
        let env = dartforge_arc_object_owned_v1(i64::from(cid::CONTEXT), 40);
        dartforge_arc_write_field_ref_v1(env, 39, child);
        dartforge_arc_release(child);
        dartforge_exception_throw(42, 1);
        let pending = dartforge_exception_peek_ref();
        let capture = dartforge_arc_env_ref_v1(env, 39);
        assert_eq!(capture, child);
        assert_eq!(dartforge_arc_observe_heap_v1(capture), 1);
        assert_ne!(dartforge_exception_pending(), 0);
        assert_eq!(dartforge_exception_peek_ref(), pending);
        dartforge_arc_retain(capture);
        dartforge_arc_release(env);
        dartforge_arc_collect();
        assert_eq!(dartforge_arc_observe_heap_v1(env), 0);
        assert_eq!(dartforge_arc_observe_heap_v1(capture), 3);
        assert_eq!(dartforge_unbox_int(capture), i64::MAX);
        dartforge_arc_release(capture);
        dartforge_exception_clear();
        dartforge_arc_collect();
        assert_eq!(dartforge_arc_observe_heap_v1(capture), 0);
    })
    .join()
    .unwrap();
}

#[test]
fn callback_code_owners_use_native_metadata_without_managed_ownership() {
    let mut expected = vec![(
        "dartforge_ffi_callback_owner_new",
        vec![],
        ResultMode::ScalarI64,
    )];
    for name in [
        "dartforge_ffi_callback_owner_published",
        "dartforge_ffi_callback_owner_prepare_retire",
        "dartforge_ffi_callback_owner_cancel_retire",
        "dartforge_ffi_callback_owner_finish_retire",
    ] {
        expected.push((name, vec![ParamMode::Scalar], ResultMode::ScalarI8));
    }
    expected.push((
        "dartforge_ffi_register_callback_owned",
        vec![
            ParamMode::NativeAddress,
            ParamMode::Scalar,
            ParamMode::Native,
            ParamMode::Scalar,
        ],
        ResultMode::ScalarI8,
    ));
    for (name, parameters, result) in expected {
        let contract = CONTRACTS.iter().find(|c| c.name == name).unwrap();
        assert_eq!(contract.parameters, parameters);
        assert_eq!(contract.result, result);
        assert!(!contract.persistent_retention && !contract.invalidates_borrows);
        assert!(!contract.may_fail && !contract.calls_dart);
        let effect = EFFECTS.iter().find(|e| e.0 == name).unwrap();
        assert_eq!((effect.1, effect.2, effect.3), (false, false, false));
    }
}
