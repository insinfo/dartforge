//! The partial table must tell references from scalars and the absence of a contract.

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

/// The indexed and byte accesses of typed lists and `codeUnitAt` (the runtime
/// paths under ARC): they borrow the receiver and only throw `RangeError`.
const TYPED_ACCESSES: &[&str] = &[
    "dartforge_native_DartForge_typed_getInt8",
    "dartforge_native_DartForge_typed_getUint8",
    "dartforge_native_DartForge_typed_getInt16",
    "dartforge_native_DartForge_typed_getUint16",
    "dartforge_native_DartForge_typed_getInt32",
    "dartforge_native_DartForge_typed_getUint32",
    "dartforge_native_DartForge_typed_getInt64",
    "dartforge_native_DartForge_typed_getUint64",
    "dartforge_native_DartForge_typed_setInt8",
    "dartforge_native_DartForge_typed_setUint8",
    "dartforge_native_DartForge_typed_setInt16",
    "dartforge_native_DartForge_typed_setUint16",
    "dartforge_native_DartForge_typed_setInt32",
    "dartforge_native_DartForge_typed_setUint32",
    "dartforge_native_DartForge_typed_setInt64",
    "dartforge_native_DartForge_typed_setUint64",
    "dartforge_native_DartForge_typed_index_int",
    "dartforge_native_DartForge_typed_index_double",
    "dartforge_native_TypedData_GetFloat32",
    "dartforge_native_TypedData_GetFloat64",
    "dartforge_native_TypedData_SetFloat32",
    "dartforge_native_TypedData_SetFloat64",
    "dartforge_native_DartForge_string_codeUnitAt",
];

/// The natives with a scalar result and a contract: borrowed Ref, exit through
/// the effects (`effects.tsv`).
const SCALAR_NATIVES: &[&str] = &[
    "dartforge_native_Closure_computeHash",
    "dartforge_native_Closure_equals",
    "dartforge_native_DartApiDLInitializeData",
    "dartforge_native_DartApiDLMajorVersion",
    "dartforge_native_DartApiDLMinorVersion",
    "dartforge_native_DartForge_Timer_new",
    "dartforge_native_DartForge_capability_new",
    "dartforge_native_DartForge_double_ceil",
    "dartforge_native_DartForge_double_floor",
    "dartforge_native_DartForge_double_hashCode",
    "dartforge_native_DartForge_double_modulo",
    "dartforge_native_DartForge_double_remainder",
    "dartforge_native_DartForge_double_round",
    "dartforge_native_DartForge_double_toInt",
    "dartforge_native_DartForge_double_truncate",
    "dartforge_native_DartForge_ffi_abi",
    "dartforge_native_DartForge_ffi_callback_new",
    "dartforge_native_DartForge_ffi_load_abi",
    "dartforge_native_DartForge_ffi_load_f32",
    "dartforge_native_DartForge_ffi_load_f64",
    "dartforge_native_DartForge_ffi_load_i16",
    "dartforge_native_DartForge_ffi_load_i32",
    "dartforge_native_DartForge_ffi_load_i64",
    "dartforge_native_DartForge_ffi_load_i8",
    "dartforge_native_DartForge_ffi_load_u16",
    "dartforge_native_DartForge_ffi_load_u32",
    "dartforge_native_DartForge_ffi_load_u64",
    "dartforge_native_DartForge_ffi_load_u8",
    "dartforge_native_DartForge_ffi_size_of",
    "dartforge_native_DartForge_hash_set_add",
    "dartforge_native_DartForge_hash_set_fill",
    "dartforge_native_DartForge_hash_map_store",
    "dartforge_native_DartForge_hash_map_fill",
    "dartforge_native_DartForge_int_hashCode",
    "dartforge_native_DartForge_json_push",
    "dartforge_native_DartForge_json_mark",
    "dartforge_native_DartForge_json_truncate",
    "dartforge_native_DartForge_math_acos",
    "dartforge_native_DartForge_math_asin",
    "dartforge_native_DartForge_math_atan",
    "dartforge_native_DartForge_math_atan2",
    "dartforge_native_DartForge_math_cos",
    "dartforge_native_DartForge_math_exp",
    "dartforge_native_DartForge_math_log",
    "dartforge_native_DartForge_math_pow",
    "dartforge_native_DartForge_math_sin",
    "dartforge_native_DartForge_math_sqrt",
    "dartforge_native_DartForge_math_tan",
    "dartforge_native_DartForge_port_open",
    "dartforge_native_DartForge_port_current",
    "dartforge_native_DartForge_port_send",
    "dartforge_native_DartForge_port_keeps_alive",
    "dartforge_native_DartForge_regexp_capture",
    "dartforge_native_DartForge_regexp_exec",
    "dartforge_native_DartForge_regexp_groups",
    "dartforge_native_DartForge_regexp_name_index",
    "dartforge_native_DartForge_regexp_n_names",
    "dartforge_native_DartForge_sb_write_if_string",
    "dartforge_native_DartForge_string_equals_object",
    "dartforge_native_DartForge_string_fill_latin1",
    "dartforge_native_DartForge_string_index_of",
    "dartforge_native_DartForge_string_region_equals",
    "dartforge_native_DartForge_string_last_index_of",
    "dartforge_native_DartForge_tls_context_key",
    "dartforge_native_DartForge_tls_context_min_version",
    "dartforge_native_DartForge_tls_filter_peer_certificate",
    "dartforge_native_DartForge_tls_filter_pending_certificate",
    "dartforge_native_DartForge_tls_filter_handshake",
    "dartforge_native_DartForge_tls_filter_process",
    "dartforge_native_DartForge_tls_x509_end",
    "dartforge_native_DartForge_tls_x509_start",
    "dartforge_native_DartForge_true",
    "dartforge_native_DartNativeApiFunctionPointer",
    "dartforge_native_DateTime_currentTimeMicros",
    "dartforge_native_DateTime_timeZoneOffsetInSeconds",
    "dartforge_native_Developer_getServiceMajorVersion",
    "dartforge_native_Developer_getServiceMinorVersion",
    "dartforge_native_Directory_GetAsyncDirectoryListerPointer",
    "dartforge_native_Double_add",
    "dartforge_native_Double_div",
    "dartforge_native_Double_doubleFromInteger",
    "dartforge_native_Double_equal",
    "dartforge_native_Double_equalToInteger",
    "dartforge_native_Double_flipSignBit",
    "dartforge_native_Double_getIsInfinite",
    "dartforge_native_Double_getIsNaN",
    "dartforge_native_Double_getIsNegative",
    "dartforge_native_Double_greaterThan",
    "dartforge_native_Double_greaterThanFromInteger",
    "dartforge_native_Double_mul",
    "dartforge_native_Double_sub",
    "dartforge_native_EventHandler_TimerMillisecondClock",
    "dartforge_native_Ffi_dl_executableLibrary",
    "dartforge_native_Ffi_dl_lookup",
    "dartforge_native_Ffi_dl_open",
    "dartforge_native_Ffi_dl_processLibrary",
    "dartforge_native_Ffi_dl_providesSymbol",
    "dartforge_native_FileSystemWatcher_GetSocketId",
    "dartforge_native_FileSystemWatcher_InitWatcher",
    "dartforge_native_FileSystemWatcher_IsSupported",
    "dartforge_native_FileSystemWatcher_WatchPath",
    "dartforge_native_File_Close",
    "dartforge_native_File_GetFD",
    "dartforge_native_File_GetPointer",
    "dartforge_native_File_OpenStdio",
    "dartforge_native_Float32x4_getSignMask",
    "dartforge_native_Float32x4_getW",
    "dartforge_native_Float32x4_getX",
    "dartforge_native_Float32x4_getY",
    "dartforge_native_Float32x4_getZ",
    "dartforge_native_Float64x2_getSignMask",
    "dartforge_native_Float64x2_getX",
    "dartforge_native_Float64x2_getY",
    "dartforge_native_Int32x4_getFlagW",
    "dartforge_native_Int32x4_getFlagX",
    "dartforge_native_Int32x4_getFlagY",
    "dartforge_native_Int32x4_getFlagZ",
    "dartforge_native_Int32x4_getSignMask",
    "dartforge_native_Int32x4_getW",
    "dartforge_native_Int32x4_getX",
    "dartforge_native_Int32x4_getY",
    "dartforge_native_Int32x4_getZ",
    "dartforge_native_Integer_addFromInteger",
    "dartforge_native_Integer_bitAndFromInteger",
    "dartforge_native_Integer_bitOrFromInteger",
    "dartforge_native_Integer_bitXorFromInteger",
    "dartforge_native_Integer_equalToInteger",
    "dartforge_native_Integer_greaterThanFromInteger",
    "dartforge_native_Integer_moduloFromInteger",
    "dartforge_native_Integer_mulFromInteger",
    "dartforge_native_Integer_shlFromInteger",
    "dartforge_native_Integer_shrFromInteger",
    "dartforge_native_Integer_subFromInteger",
    "dartforge_native_Integer_truncDivFromInteger",
    "dartforge_native_Integer_ushrFromInteger",
    "dartforge_native_Mint_bitLength",
    "dartforge_native_Mint_bitNegate",
    "dartforge_native_Namespace_GetDefault",
    "dartforge_native_Namespace_GetPointer",
    "dartforge_native_OSError_inProgressErrorCode",
    "dartforge_native_Object_equals",
    "dartforge_native_Object_getHash",
    "dartforge_native_Platform_NumberOfProcessors",
    "dartforge_native_Process_GetExitCode",
    "dartforge_native_Process_KillPid",
    "dartforge_native_Process_Pid",
    "dartforge_native_Process_Start",
    "dartforge_native_Random_initialSeed",
    "dartforge_native_RawSocketOption_GetOptionValue",
    "dartforge_native_SecureRandom_getBytes",
    "dartforge_native_SendPort_get_id",
    "dartforge_native_ServerSocket_Accept",
    "dartforge_native_Smi_bitLength",
    "dartforge_native_Smi_bitNegate",
    "dartforge_native_SocketBase_IsBindError",
    "dartforge_native_Socket_Available",
    "dartforge_native_Socket_AvailableDatagram",
    "dartforge_native_Socket_GetFD",
    "dartforge_native_Socket_GetSocketId",
    "dartforge_native_Socket_GetStdioHandle",
    "dartforge_native_Socket_HasPendingWrite",
    "dartforge_native_Socket_SendTo",
    "dartforge_native_Socket_WriteList",
    "dartforge_native_Stopwatch_frequency",
    "dartforge_native_Stopwatch_now",
    "dartforge_native_Timeline_getNextTaskId",
    "dartforge_native_Timeline_getTraceClock",
    "dartforge_native_Timeline_isDartStreamEnabled",
    "dartforge_native_Uri_isWindowsPlatform",
];

/// The natives without a result that have a contract, generated the same way.
const NATIVES_WITHOUT_RESULT: &[&str] = &[
    "dartforge_native_DartForge_GrowableList_reserve",
    "dartforge_native_DartForge_List_copy",
    "dartforge_native_DartForge_List_copyRange",
    "dartforge_native_DartForge_List_fill",
    "dartforge_native_DartForge_List_fillRange",
    "dartforge_native_DartForge_Timer_cancel",
    "dartforge_native_DartForge_check_future_value",
    "dartforge_native_DartForge_class_transferable",
    "dartforge_native_DartForge_ffi_callback_delete",
    "dartforge_native_DartForge_ffi_callback_keep",
    "dartforge_native_DartForge_ffi_copy",
    "dartforge_native_DartForge_ffi_store_abi",
    "dartforge_native_DartForge_ffi_store_f32",
    "dartforge_native_DartForge_ffi_store_f64",
    "dartforge_native_DartForge_ffi_store_i16",
    "dartforge_native_DartForge_ffi_store_i32",
    "dartforge_native_DartForge_ffi_store_i64",
    "dartforge_native_DartForge_ffi_store_i8",
    "dartforge_native_DartForge_ffi_store_u16",
    "dartforge_native_DartForge_ffi_store_u32",
    "dartforge_native_DartForge_ffi_store_u64",
    "dartforge_native_DartForge_ffi_store_u8",
    "dartforge_native_DartForge_finalizer_attach",
    "dartforge_native_DartForge_finalizer_attach_native",
    "dartforge_native_DartForge_finalizer_detach",
    "dartforge_native_DartForge_print",
    "dartforge_native_DartForge_port_close",
    "dartforge_native_DartForge_port_set_keep_alive",
    "dartforge_native_DartForge_ports_dispatcher",
    "dartforge_native_DartForge_sb_write",
    "dartforge_native_DartForge_sb_write_char_code",
    "dartforge_native_DartForge_scheduleImmediate",
    "dartforge_native_DartForge_set_continuation_type",
    "dartforge_native_DartForge_string_split_by_code",
    "dartforge_native_DartForge_tls_context_alpn",
    "dartforge_native_DartForge_tls_context_set_min_version",
    "dartforge_native_DartForge_tls_context_new",
    "dartforge_native_DartForge_tls_context_builtin_roots",
    "dartforge_native_DartForge_tls_filter_decide",
    "dartforge_native_DartForge_tls_filter_destroy",
    "dartforge_native_DartForge_tls_filter_new",
    "dartforge_native_DartForge_tls_filter_register_keys",
    "dartforge_native_DartForge_tls_x509_adopt",
    "dartforge_native_DartForge_typed_memMove1",
    "dartforge_native_DartForge_typed_memMove16",
    "dartforge_native_DartForge_typed_memMove2",
    "dartforge_native_DartForge_typed_memMove4",
    "dartforge_native_DartForge_typed_memMove8",
    "dartforge_native_Developer_getServerInfo",
    "dartforge_native_Developer_webServerControl",
    "dartforge_native_Directory_FillWithDirectoryListing",
    "dartforge_native_Directory_SetAsyncDirectoryListerPointer",
    "dartforge_native_Error_trySetStackTrace",
    "dartforge_native_EventHandler_SendData",
    "dartforge_native_Ffi_dl_close",
    "dartforge_native_FileSystemWatcher_CloseWatcher",
    "dartforge_native_FileSystemWatcher_UnwatchPath",
    "dartforge_native_File_SetPointer",
    "dartforge_native_Filter_CreateZLibDeflate",
    "dartforge_native_Filter_CreateZLibInflate",
    "dartforge_native_Filter_Process",
    "dartforge_native_GrowableList_setData",
    "dartforge_native_GrowableList_setIndexed",
    "dartforge_native_Isolate_sendOOB",
    "dartforge_native_Isolate_spawnFunction",
    "dartforge_native_Isolate_spawnUri",
    "dartforge_native_List_setIndexed",
    "dartforge_native_Process_ClearSignalHandler",
    "dartforge_native_Process_SetExitCode",
    "dartforge_native_Process_Sleep",
    "dartforge_native_Socket_GetRawOption",
    "dartforge_native_Socket_JoinMulticast",
    "dartforge_native_Socket_LeaveMulticast",
    "dartforge_native_Socket_SetOption",
    "dartforge_native_Socket_SetRawOption",
    "dartforge_native_Socket_SetSocketId",
    "dartforge_native_Timeline_reportTaskEvent",
    "dartforge_native_TypedDataBase_setClampedRange",
    "dartforge_native_TypedData_SetFloat32x4",
    "dartforge_native_TypedData_SetFloat64x2",
    "dartforge_native_TypedData_SetInt32x4",
    "dartforge_native_WeakProperty_setKey",
    "dartforge_native_WeakProperty_setValue",
    "dartforge_native_WeakReference_setTarget",
];

#[test]
fn arc_contracts_cover_exports_without_inventing_contracts_for_other_externs() {
    let audited: Vec<_> = NAMES
        .iter()
        .filter(|n| {
            n.starts_with("dartforge_arc_")
                || TYPED_ACCESSES.contains(n)
                || SCALAR_NATIVES.contains(n)
                || NATIVES_WITHOUT_RESULT.contains(n)
                || matches!(
                    **n,
                    "dartforge_native_DartForge_Timer_tick"
                        | "dartforge_ffi_callback_late_calls"
                        | "dartforge_ffi_callback_late_return"
                        | "dartforge_ffi_callback_owner_cancel_retire"
                        | "dartforge_ffi_callback_owner_finish_retire"
                        | "dartforge_ffi_callback_owner_new"
                        | "dartforge_ffi_callback_owner_prepare_retire"
                        | "dartforge_ffi_callback_owner_published"
                        | "dartforge_ffi_register_callback_owned"
                        | "dartforge_ffi_callback_sync"
                        | "dartforge_native_DartForge_ffi_callback_sync_claim"
                        | "dartforge_native_DartForge_ffi_callback_sync_complete"
                        | "dartforge_native_DartForge_ffi_callback_sync_new"
                        | "dartforge_native_DartForge_event_next_deadline_micros"
                        | "dartforge_native_DartForge_isolate_thread_id"
                        | "dartforge_native_DartForge_gc_policy_supported"
                        | "dartforge_native_DartForge_gc_policy_elapsed_micros"
                        | "dartforge_native_DartForge_gc_policy_defer"
                        | "dartforge_native_DartForge_gc_policy_cancel"
                        | "dartforge_native_DartForge_gc_policy_request_idle"
                        | "dartforge_native_DartForge_gc_policy_collections"
                        | "dartforge_native_DartForge_native_pump_supported"
                        | "dartforge_native_DartForge_native_pump_enable"
                        | "dartforge_native_DartForge_native_pump_disable"
                        | "dartforge_native_DartForge_native_pump_dispatcher_supported"
                        | "dartforge_native_DartForge_native_pump_set_dispatcher"
                        | "dartforge_native_DartForge_native_pump_clear_dispatcher"
                        | "dartforge_gc_global_root"
                        | "dartforge_mark_constant"
                        | "dartforge_gc_collect"
                        | "dartforge_mark_permanent"
                        | "dartforge_native_DartForge_record_fieldAt"
                        | "dartforge_native_DartForge_record_numFields"
                        | "dartforge_native_DartForge_record_shape"
                        | "dartforge_print_handle"
                        | "dartforge_exception_pending"
                        | "dartforge_pending_interrupt"
                        | "dartforge_pending_out_of_memory"
                        | "dartforge_safepoint"
                        | "dartforge_exception_clear"
                        | "dartforge_exception_catchable"
                        | "dartforge_member_rejected"
                        | "dartforge_args_match"
                        | "dartforge_late_field_initialized"
                        | "dartforge_late_field_initializing"
                        | "dartforge_late_field_mark_initialized"
                        | "dartforge_late_field_set_initializing"
                        | "dartforge_arg_index"
                        | "dartforge_rti_set"
                        | "dartforge_rti_named_record"
                        | "dartforge_equal"
                        | "dartforge_rti_recipe"
                        | "dartforge_rti_eval"
                        | "dartforge_rti_e"
                        | "dartforge_rti_as"
                        | "dartforge_rti_as_with_context"
                        | "dartforge_is_subclass"
                        | "dartforge_nsm_call"
                        | "dartforge_nsm_closure"
                        | "dartforge_tearoff_check_shape"
                        | "dartforge_string_check_room"
                        | "dartforge_rti_type_equal"
                        | "dartforge_rti_type_hash"
                        | "dartforge_unbox_int"
                        | "dartforge_unbox_double"
                        | "dartforge_unbox_bool"
                        | "dartforge_value_class"
                        | "dartforge_list_append"
                        | "dartforge_rti_init_table"
                        | "dartforge_rti_init_table_compressed"
                        | "dartforge_ffi_closure_address"
                        | "dartforge_ffi_pointer_address"
                        | "dartforge_ffi_compound_address"
                        | "dartforge_ffi_compound_write"
                        | "dartforge_ffi_native_symbol"
                        | "dartforge_rti_tuple_join"
                        | "dartforge_rti_tuple_len"
                        | "dartforge_rti_bound"
                        | "dartforge_rti_instantiated_type"
                        | "dartforge_args_set_tuple"
                        | "dartforge_ffi_handles_open"
                        | "dartforge_ffi_handle_new"
                        | "dartforge_ffi_handles_close"
                        | "dartforge_stack_trace_enter"
                        | "dartforge_stack_trace_exit"
                        | "dartforge_typed_fill_int"
                        | "dartforge_typed_fill_double"
                )
        })
        .collect();
    assert_eq!(audited.len(), CONTRACTS.len());
    for name in audited {
        let c = CONTRACTS.iter().find(|c| c.name == *name).unwrap();
        let effect = EFFECTS.iter().find(|e| e.0 == c.name).unwrap();
        assert_eq!(effect.2, c.may_fail);
        assert_eq!(effect.3, c.calls_dart);
        assert!(!c.calls_dart || c.invalidates_borrows);
    }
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
    assert!(!CONTRACTS.iter().any(|c| c.name == "dartforge_allocate"));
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
