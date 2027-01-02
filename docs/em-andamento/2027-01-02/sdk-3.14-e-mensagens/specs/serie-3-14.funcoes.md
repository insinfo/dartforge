# Série 3.14.5: funções que cada diff muda

Gerado dos diffs (contexto de cada trecho).

## pendencias-docs
- `docs/BUGS-DART-UPSTREAM.md`: `buscas desse dia só apareceram as *issues* citadas. Buscar de novo antes de abr`; `void main() {`; `void main() => print('${H().value} ${H().value} ${T().value}');`
- `docs/PENDENCIAS.md`: `definição de escopo do produto antes de implementar) · **diferença aceita**`

## n79b-ffi-accessor-fields
- `corpus/native/521_ffi_accessor_fields.dart`: arquivo inteiro
- `crates/emit_native/src/lower/ffi.rs`: `use super::closures::{DefaultValue, EntryParam};`; `pub enum FieldType {`; `impl Computation<'_, '_> {`; `novo ou mudado: field_type`; `impl<'a, 'c> FnBuilder<'a, 'c> {`; `novo ou mudado: ffi_member_address`; `novo ou mudado: ffi_field_accessor`
- `crates/emit_native/src/lower/sdk_source.rs`: `impl<'a, 'c> FnBuilder<'a, 'c> {`
- `crates/types/src/phase_ffi.rs`: `pub struct LayoutAnnotations {`; `novo ou mudado: compound_members`; `impl<'a> V<'a> {`
- `crates/types/tests/ffi_layout.rs`: `fn a_field_without_a_layout_is_refused() {`

## d0-ci-sdk-3-14
- `.github/workflows/proof.yml`: `jobs:`

## d1-sdk-version
- `corpus/native/368_a_field_or_a_getter_named_call.dart`: arquivo inteiro
- `crates/cli/src/macros.rs`: `pub fn run(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>`
- `crates/dev/src/lib.rs`: `impl Session {`
- `crates/elements/examples/overlay_symbols.rs`: `novo ou mudado: main`
- `crates/elements/src/environment.rs`: `mod tests {`
- `crates/elements/src/lib.rs`: `pub mod redeclare;`
- `crates/elements/src/load.rs`: `fn load_lenient_(`; `fn unescaped(uri: &str) -> Option<String> {`; `fn unit_features(`; `fn uri_on_disk(uri: &str, package_config: &PackageConfig) -> Option<String> {`; `fn get_or_create_library(`; `fn resolve_directive_target(`; `mod conditional_import_context_tests {`
- `crates/elements/src/sdk.rs`: `pub struct SdkLibrary {`; `novo ou mudado: parse`; `novo ou mudado: of_lib`; `novo ou mudado: fmt`; `impl LanguageOptions {`; `novo ou mudado: apply`; `novo ou mudado: outside_range`; `impl SdkLayout {`; `novo ou mudado: section_of_version`; `novo ou mudado: merged_file`; `novo ou mudado: newest_language`; `novo ou mudado: set_language`; `novo ou mudado: require_supported`; `novo ou mudado: platform_features`; `novo ou mudado: reads_the_version_of_a_built_sdk_and_of_a_checkout`; `novo ou mudado: the_ceiling_of_the_language_option_is_the_newest_of_the_tool_and_the_sdk`; `novo ou mudado: an_unsupported_sdk_is_refused_by_its_version`; `novo ou mudado: an_overlay_has_what_changes_in_each_version`; `novo ou mudado: reads_the_support_keys_of_both_formats`
- `crates/elements/src/sdk_cache.rs`: `impl SdkCache {`; `fn parse(`
- `crates/elements/src/sdk_symbols.rs`: `novo ou mudado: with_declarations`; `novo ou mudado: with_imports`; `novo ou mudado: declaration_texts`; `novo ou mudado: declarations`; `novo ou mudado: start_with_metadata`; `novo ou mudado: function_name`; `novo ou mudado: write_by_content`; `novo ou mudado: threads_that_write_the_same_file_all_get_it`; `novo ou mudado: merge`; `novo ou mudado: takes_replaces_adds_and_removes`; `novo ou mudado: the_imports_go_before_the_parts`; `novo ou mudado: a_name_that_is_not_there_is_an_error`
- `crates/elements/tests/versions.rs`: `fn feature_disabled_by_version_is_parser_diagnostic() {`; `novo ou mudado: platform_libraries_have_the_version_of_the_sdk`; `novo ou mudado: a_part_may_name_its_library_by_its_package_uri`
- `crates/emit_js/examples/compile_errors.rs`: `fn run() {`
- `crates/emit_js/src/lib.rs`: `pub fn compile_with_options<R>(`; `pub fn write_with_options(`; `novo ou mudado: require_supported_sdk`; `pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {`
- `crates/emit_native/src/driver.rs`: `fn loaded_sdk_objects(objects: &[PathBuf], llvm_ir: &str) -> Vec<PathBuf> {`
- `crates/emit_native/src/hir.rs`: `pub enum OpSimd {`; `pub struct Module {`
- `crates/emit_native/src/lib.rs`: `fn emit_ir_internal(`
- `crates/emit_native/src/llvm/mod.rs`: `impl<'a> LlvmEmitter<'a> {`
- `crates/emit_native/src/llvm/simd.rs`: `pub const DECLARATIONS: &str = "declare <4 x float> @llvm.fabs.v4f32(<4 x float>`; `impl LlvmEmitter<'_> {`
- `crates/emit_native/src/lower/simd.rs`: `impl<'a, 'c> FnBuilder<'a, 'c> {`; `novo ou mudado: api_314`
- `crates/emit_native/src/pruning/allocation_inventory/imports/tests.rs`: `fn actual_selected_sdk_inventory_loads_without_authorizing_opaque_startup() {`
- `crates/emit_native/src/sdk_module.rs`: `pub fn overlay_dir() -> PathBuf {`; `novo ou mudado: load_overlaid_sdk`; `novo ou mudado: wasm_supports`

## d2-js-patches-3-14
- `crates/emit_js/src/sdk_patches.rs`: `const DEVELOPER: &str = "_internal/js_dev_runtime/patch/developer_patch.dart";`; `mixin _UnmodifiableTypedListMixin<N, L extends List<N>, TD extends TypedData>`; `novo ou mudado: patches_of`; `const LEGACY_PATCHES: &[(Option<&str>, &str, &str, &str)] = &[`; `fn switched_off(switch: Option<&str>) -> bool {`; `fn normalize(p: &Path) -> PathBuf {`; `mod tests {`; `novo ou mudado: the_patches_of_3_14_are_of_3_14`
- `crates/emit_js/src/sdk_patches/v3_14.rs`: arquivo inteiro

## d3-js-dev-runtime-3-14
- `crates/emit_js/src/lib.rs`: `pub fn write_with_options(`; `pub fn patch_dart_sdk(text: &str) -> std::borrow::Cow<'_, str> {`

## d4-native-sdk-3-14
- `corpus/native/537_record_shapes_beside_the_library.dart`: arquivo inteiro
- `crates/elements/tests/overlay_versions.rs`: `novo ou mudado: overlay`; `novo ou mudado: read`; `novo ou mudado: texts`; `novo ou mudado: strings`; `novo ou mudado: left`; `novo ou mudado: has`; `novo ou mudado: problems`; `novo ou mudado: the_lists_of_later_sdks_follow_our_library`; `novo ou mudado: a_list_that_fell_behind_says_what_to_add`
- `crates/emit_native/examples/arc_audit_pipeline.rs`: `fn audit(entry: &Path, sdk_in_group: bool, externs_inventory: bool) -> Result<()`; `fn lower_sdk_for_audit(`
- `crates/emit_native/src/context.rs`: `pub struct Context<'a> {`; `impl<'a> Context<'a> {`; `novo ou mudado: shapes_of_the_sdk_first`; `novo ou mudado: defined_shapes`; `novo ou mudado: shape_unit`; `novo ou mudado: library_of`; `impl IdTable {`; `novo ou mudado: record_shapes_of`; `pub fn sdk_class_ids(program: &Program, interner: &Interner, compiled: &[bool])`; `fn mixed_in_classes(`; `novo ou mudado: the_id_table_comes_back_from_its_text`
- `crates/emit_native/src/lib.rs`: `fn emit_ir_internal(`
- `crates/emit_native/src/llvm/tests/static_image_registration.rs`: `fn delegation_never_enables_static_storage_or_registration() {`
- `crates/emit_native/src/lower/double_identity/selected_sdk_manifest.json`: arquivo inteiro
- `crates/emit_native/src/lower/ffi.rs`: `impl<'a, 'c> FnBuilder<'a, 'c> {`
- `crates/emit_native/src/lower/literals.rs`: `impl<'a, 'c> FnBuilder<'a, 'c> {`
- `crates/emit_native/src/lower/mod.rs`: `fn lower_globals_and_rest(ctx: &Context, mut module: Module) -> Module {`
- `crates/emit_native/src/lower/records.rs`: `novo ou mudado: equal_symbol`; `impl<'a, 'c> FnBuilder<'a, 'c> {`
- `crates/emit_native/src/lower/sdk_source.rs`: `pub fn lower_adapters_and_tables(ctx: &Context, module: &mut Module) {`; `novo ou mudado: shape_table_symbol`; `impl<'a, 'c> FnBuilder<'a, 'c> {`; `pub fn record_shape_tables(ctx: &Context, module: &mut Module) {`
- `crates/emit_native/src/natives.rs`: `pub const INTRINSICS: &[(&str, &str)] = &[`; `pub const NATIVES: &[NativeEntry] = &[`; `pub fn in_unified_space(name: &str) -> Option<(Package, bool)> {`; `mod inventory {`
- `crates/emit_native/src/sdk_module.rs`: `pub const WASM_SOURCE_LIBRARIES: &[&str] = &[`; `novo ou mudado: source_libraries_with`; `novo ou mudado: is_source_library`; `novo ou mudado: source_libraries`; `novo ou mudado: source_libraries_of`; `pub fn measure_sdk_inference(lib_dir: &Path) -> Result<Vec<LibraryInference>, St`; `pub fn tearoff_registration_symbol(record: &str) -> String {`; `fn load_source_libraries(`; `pub fn sdk_class_ids(`; `fn emit_sdk_modules(`; `fn sdk_key_with_overlay(`; `pub fn compiled_sdk_for(`; `pub fn measure_sdk_lowering(lib_dir: &Path) -> Result<Vec<SdkMember>, String> {`; `mod tests {`
- `crates/runtime/build.rs`: `const FRAGMENTS: &[&str] = &[`
- `crates/runtime/effects.tsv`: `dartforge_ffi_register_compound	1	1	0`; `dartforge_native_Crypto_GetRandomBytes	1	1	1`; `dartforge_native_DartForge_record_numFields	0	0	0`; `dartforge_native_DateTime_currentTimeMicros	1	1	0`; `dartforge_native_Timeline_getNextTaskId	1	1	0`
- `crates/runtime/ownership.tsv`: `dartforge_native_Socket_SetOption	ref:borrow,i64:scalar,i64:scalar,ref:borrow	vo`
- `crates/runtime/src/events.rs`: `pub extern "C" fn dartforge_event_loop(call: extern "C" fn(i64) -> i64) {`
- `crates/runtime/src/ffi_native_api.rs`: `pub extern "C" fn dartforge_native_DartNativeApiFunctionPointer(name: i64) -> i6`; `novo ou mudado: dl_api_version`; `fn api_data() -> usize {`
- `crates/runtime/src/io_watcher.rs`: `mod fs_event {`; `const EVENT_READ_SIZE: usize = 4096;`; `novo ou mudado: dartforge_native_DartForge_FileSystemWatcher_events`; `novo ou mudado: dartforge_file_watch_destroy`; `novo ou mudado: event_of`; `novo ou mudado: ready_events`; `pub extern "C" fn dartforge_native_FileSystemWatcher_ReadEvents(id: i64, file_pa`
- `crates/runtime/src/isolates.rs`: `fn shut_down_isolate() {`; `novo ou mudado: drains_after_error`
- `crates/runtime/src/natives_developer.rs`: `pub extern "C" fn dartforge_native_Developer_registerExtension(method: i64, hand`; `pub extern "C" fn dartforge_native_Developer_getServiceMajorVersion() -> i64 {`; `pub extern "C" fn dartforge_native_Timeline_isDartStreamEnabled() -> u8 {`; `novo ou mudado: dartforge_native_Developer_NativeRuntime_streamTimelineTo`; `novo ou mudado: dartforge_native_Developer_NativeRuntime_stopStreamingTimeline`; `novo ou mudado: dartforge_native_Timer_postTimerEvent`
- `crates/runtime/src/natives_system.rs`: `novo ou mudado: library_since`
- `crates/runtime/src/regexp.rs`: `enum ReItem {`; `enum ReNode {`; `enum ReOp {`; `struct ReEngine {`; `struct ReProgram {`; `struct ReParser<'a> {`; `type ReResult<T> = Result<T, String>;`; `novo ou mudado: error`; `impl<'a> ReParser<'a> {`; `novo ou mudado: duplicate`; `novo ou mudado: group_modes`; `novo ou mudado: read_char`; `fn hex_re(c: u32) -> Option<u32> {`; `fn resolve_re_names(no: &mut ReNode, names: &[(String, usize)]) -> ReResult<()>`; `novo ou mudado: compile_re`; `fn compile_re(pattern: &[u16], multiline: bool, sensitive: bool, unicode: bool,`; `novo ou mudado: property`; `novo ou mudado: numbers`; `novo ou mudado: ranges`; `novo ou mudado: has`; `novo ou mudado: case`; `impl ReCase {`; `impl ReSet {`; `novo ou mudado: re_anchored`; `novo ou mudado: within`; `impl ReProgram {`; `impl<U: Copy + Into<u32>> ReMachine<'_, U> {`; `novo ou mudado: in_word`; `novo ou mudado: reference`; `handle {h}"`; `novo ou mudado: re_from_pattern_with`; `novo ou mudado: re_from_pattern`; `novo ou mudado: re_from_pattern_es2025`; `fn regexp_match_at(h: i64, t: crate::text::TextRef<'_>, start: usize) -> Option<`; `novo ou mudado: compile_re_object`; `pub extern "C" fn dartforge_native_DartForge_regexp_compile(`; `novo ou mudado: dartforge_native_DartForge_regexp_compile`; `novo ou mudado: dartforge_native_DartForge_regexp_compile_es2025`; `pub extern "C" fn dartforge_native_DartForge_regexp_capture(i: i64) -> i64 {`; `novo ou mudado: compile_with`; `novo ou mudado: compile`; `novo ou mudado: es2025_syntax_has_the_results_of_node`; `mod regexp_tests {`
- `crates/runtime/src/regexp_tables_es2025.rs`: arquivo inteiro
- `crates/runtime/src/simd.rs`: `fn simd_max<T: PartialOrd>(a: T, b: T) -> T {`; `novo ou mudado: simd_of_3_14`; `novo ou mudado: lane_min`; `novo ou mudado: lane_max`; `novo ou mudado: ieee_min`; `novo ou mudado: ieee_max`; `pub extern "C" fn dartforge_native_Float32x4_div(a: i64, b: i64) -> i64 {`; `pub extern "C" fn dartforge_native_Float64x2_div(a: i64, b: i64) -> i64 {`; `fn percent_f(x: f64) -> String {`; `fn simd_string(h: i64) -> Option<String> {`
- `crates/runtime/src/typed_data.rs`: `pub extern "C" fn dartforge_native_DartForge_typed_memMove16(this: i64, start: i`; `novo ou mudado: dartforge_native_TypedDataBase_memEquals`
- `crates/runtime/tests/ownership.rs`: `const SCALAR_NATIVES: &[&str] = &[`
- `crates/runtime/tools/regexp_tables.dart`: `Sund Sundanese|Sylo Syloti_Nagri|Syrc Syriac|Tagb Tagbanwa|Takr Takri|Tale Tai_L`; `List<String> refused(String property) {`; `int classes(bool unicode) {`
- `native_sdk/3.14/async/async_patch.dart`: arquivo inteiro
- `native_sdk/3.14/async/schedule_microtask_patch.dart`: arquivo inteiro
- `native_sdk/3.14/collection/compact_hash.dart`: arquivo inteiro
- `native_sdk/3.14/core/regexp_patch.dart`: arquivo inteiro
- `native_sdk/3.14/ffi/ffi_dynamic_library_patch.dart`: arquivo inteiro
- `native_sdk/3.14/ffi/ffi_native_finalizer_patch.dart`: arquivo inteiro
- `native_sdk/3.14/ffi/ffi_patch.dart`: arquivo inteiro
- `native_sdk/3.14/io/file_patch.dart`: arquivo inteiro
- `native_sdk/3.14/io/io_service_patch.dart`: arquivo inteiro
- `native_sdk/3.14/vm/_vm.dart`: arquivo inteiro
- `native_sdk/core/integers.dart`: `final class _Smi extends _IntegerImplementation {`
- `native_sdk/core/string_patch.dart`: `abstract final class _StringBase implements String {`
- `native_sdk/isolate/isolate_patch.dart`: `final class _ReceivePortImpl extends Stream implements ReceivePort {`; `final class _RawReceivePort implements RawReceivePort {`; `final class _SendPort implements SendPort {`; `final class Isolate {`
- `native_sdk/libraries.json`: arquivo inteiro
- `native_sdk/wasm/errors_patch.dart`: `class NoSuchMethodError {`

## d5-representation-comma
- `crates/frontend/src/parser/declarations.rs`: `impl<'s, 'i> Parser<'s, 'i> {`
- `crates/frontend/tests/versions.rs`: `fn null_aware_only_in_38() {`; `novo ou mudado: representation_field_trailing_comma_from_313`

## d6-cfe-3-14-verdicts
- `corpus/js/244_deferred_antes_de_carregar/main.dart`: `void main() async {`
- `corpus/js/282_accepted_by_the_cfe.dart`: `enum Level {`; `void main() {`
- `corpus/js/289_constants_of_the_cfe.dart`: `extension type const ListBox<E>(List<E> items) implements Box<List<E>> {}`; `void main() {`
- `corpus/js/375_escrita_dinamica_em_campo_final/main.dart`: `class SubIface extends ViaIface {`
- `corpus/js/434_dynamic_operand_of_equality.dart`: arquivo inteiro
- `corpus/js/621_instantiated_alias_of_a_plain_class.dart`: arquivo inteiro
- `corpus/js/654_an_object_whose_call_is_a_field_or_a_getter.dart`: arquivo inteiro
- `corpus/js/706_private_implementation_of_another_type/main.dart`: arquivo inteiro
- `corpus/js/720_initializer_of_a_variable_without_a_type.dart`: arquivo inteiro
- `corpus/js/721_abstract_covariant_setter_of_a_mixin.dart`: arquivo inteiro
- `corpus/js/721_abstract_covariant_setter_of_a_mixin.expected.txt`: arquivo inteiro
- `corpus/js/723_constant_null_check.dart`: arquivo inteiro
- `corpus/js/724_static_final_of_an_extension_without_a_value.dart`: arquivo inteiro
- `crates/analysis/src/rejection/analyzer_only.rs`: `use dartforge_diagnostics::{Diagnostic, Span};`; `pub(super) fn analyzer_only(`
- `crates/differential/production_levels.tsv`: arquivo inteiro
- `crates/differential/src/corpus.rs`: `pub struct Header {`; `pub fn sdk_wrong_text_failure(text: &str) -> Option<&'static str> {`; `novo ou mudado: read_header_for`; `pub fn read_header(source: &str) -> Header {`; `novo ou mudado: with_sdk`; `novo ou mudado: for_sdk`; `impl Program {`; `mod tests {`; `novo ou mudado: a_header_of_a_later_sdk`; `novo ou mudado: a_defect_that_a_later_sdk_fixed`
- `crates/elements/src/model.rs`: `impl Program {`; `novo ou mudado: platform_since`
- `crates/emit_js/tests/rejection.rs`: `mod integer_literals;`; `novo ou mudado: errors`; `fn errors_and_warnings(`; `novo ou mudado: cases`; `novo ou mudado: check`; `fn check(cases: &str) -> usize {`; `novo ou mudado: default_sdk`; `novo ou mudado: with_a_large_stack`; `novo ou mudado: what_the_specification_forbids_is_refused`; `novo ou mudado: the_verdicts_are_the_cfes`; `novo ou mudado: the_verdicts_of_3_14_are_the_cfes`; `novo ou mudado: the_rules_of_interop_of_3_14_are_those_of_dart2js`; `fn prefixed_enum_constants_in_constructor_initializers() {`; `fn a_part_sees_the_deferred_prefixes_of_its_library() {`
- `crates/emit_js/tests/rejection/cfe_3_14_5.txt`: arquivo inteiro
- `crates/emit_js/tests/rejection/cfe_3_6_2.txt`: `void main() { switch (1.0) { case 1.0: break; } }`
- `crates/emit_js/tests/rejection/integer_literals.rs`: `fn check() {`
- `crates/emit_js/tests/rejection/interop_3_14_5.txt`: arquivo inteiro
- `crates/frontend/src/features.rs`: `impl LanguageVersion {`
- `crates/types/src/const_eval/evaluation.rs`: `pub struct Invalid {`; `pub struct Engine<'a> {`; `impl<'a> Engine<'a> {`
- `crates/types/src/const_eval/verifier.rs`: `impl Verifier<'_, '_> {`; `novo ou mudado: report_at_the_node`
- `crates/types/src/inference/expr.rs`: `fn constructor_tearoff(`
- `crates/types/src/inference/functions.rs`: `fn cfe_redirect_arguments(`; `pub(crate) fn infer_untyped_variable_type(inf: &mut BodyInferrer<'_>, vid: Varia`
- `crates/types/src/override_checks.rs`: `impl Ctx<'_> {`

## d7-js-is-a-and-recipes-3-14
- `crates/elements/src/js_interop.rs`: `novo ou mudado: is_a_helper`
- `crates/elements/src/lib.rs`: `pub mod frozen;`
- `crates/emit_js/src/call.rs`: `impl<'m, 'a> FnEmitter<'m, 'a> {`
- `crates/emit_js/src/own_sdk.rs`: `pub(crate) fn emit_sdk_module(`
- `crates/types/src/resolved.rs`: `impl UnitBodyTypes {`; `novo ou mudado: is_a_type`
- `crates/world/src/impact.rs`: `fn enum_constant(m: &mut Engine<'_>, v: VariableId) {`; `novo ou mudado: is_a_helpers`; `fn expr(m: &mut Engine<'_>, ctx: &Context, id: ExprId) {`

## d8-corpus-sdk-3-14
- `corpus/modern/641_continue_to_a_labelled_pattern_loop.dart`: arquivo inteiro
- `corpus/native/794_the_service_version_and_isolate_ids.dart`: arquivo inteiro
- `corpus/native/965_cancel_pause_and_errors_of_async_generators.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/01_one_bit_count.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/02_int32x4_lanes.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/03_representation_field_comma.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/04_typed_list_range_equals.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/05_core_and_async_api.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/06_js_interop_api.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/07_dotted_names_of_interop_members.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/08_aliases_of_the_type_of_is_a/main.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/08_aliases_of_the_type_of_is_a/mine.dart`: arquivo inteiro
- `corpus/sdk-3.14/js/08_aliases_of_the_type_of_is_a/shapes.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/01_one_bit_count.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/02_int32x4_lanes.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/03_ffi_array_variable_dimension.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/04_representation_field_comma.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/05_typed_list_range_equals.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/06_core_and_async_api.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/07_ffi_and_io_api.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/08_native_finalizer_callback.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/09_regular_expressions.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/10_simd_values_and_protocol_versions.dart`: arquivo inteiro
- `corpus/sdk-3.14/native/11_zone_of_async_generators.dart`: arquivo inteiro
- `crates/differential/src/lib.rs`: `impl Limiter {`; `novo ou mudado: emit_corpus_ir`
- `crates/differential/src/main.rs`: `fn ir_determinism(env: &Environment, programs: &[Program], workers: &[usize]) {`; `fn investigate_divergence(env: &Environment, program: &Program, n: usize, limite`; `fn main() {`
- `crates/differential/src/oracles.rs`: `fn wasm_executor() -> String {`; `novo ou mudado: dartforge_native_ir`; `novo ou mudado: dartforge_native_ir_jit`; `novo ou mudado: emit_program_ir`; `pub fn dartforge_jit(`

## d9-js-enum-order
- `crates/emit_js/src/module.rs`: `pub(crate) fn order_classes(ctx: &Ctx, classes: &[ClassId]) -> Vec<ClassId> {`

## d10-js-interop-library-3-14
- `crates/emit_js/src/body.rs`: `impl<'m, 'a> FnEmitter<'m, 'a> {`; `novo ou mudado: static_member_ref`
- `crates/emit_js/src/call.rs`: `impl<'m, 'a> FnEmitter<'m, 'a> {`
- `crates/emit_js/src/ctx.rs`: `impl<'a> Ctx<'a> {`
- `crates/emit_js/src/expr.rs`: `impl<'m, 'a> FnEmitter<'m, 'a> {`
- `crates/emit_js/src/extension_type.rs`: `impl<'m, 'a> FnEmitter<'m, 'a> {`; `novo ou mudado: ext_type_function`; `novo ou mudado: ddc_ext_type_function`
- `crates/emit_js_production/tests/external_result_types.rs`: `novo ou mudado: results_of_type_parameters_are_checked`; `novo ou mudado: open_type_parameters_keep_their_checks`
- `crates/emit_js_production/tests/programs/external_result_types/expected.txt`: arquivo inteiro
- `crates/emit_js_production/tests/programs/external_result_types/main.dart`: arquivo inteiro

## d11-native-reviewed-sources-3-14
- `crates/emit_native/src/lower/double_identity.rs`: `use dartforge_elements::model::{Element, FunctionElementId, FunctionKind, Functi`; `pub(super) fn certified(ctx: &Context) -> bool {`
- `crates/emit_native/src/lower/double_identity/selected_sdk.rs`: `pub(super) fn core_fingerprint(ctx: &Context) -> Option<String> {`; `pub(super) fn trusted_sources(ctx: &Context) -> bool {`
- `crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json`: arquivo inteiro
- `crates/emit_native/src/lower/double_identity/tests.rs`: `fn with_entry_context(`; `novo ou mudado: with_sdk_context`; `fn actual_format_widened_booleans_preserve_all_eight_checked_return_rewrites() {`; `novo ou mudado: selected_manifest`; `novo ou mudado: check_selected_sources`; `novo ou mudado: the_sources_of_3_14_are_the_reviewed_ones`
- `crates/emit_native/src/lower/primitive_clamp.rs`: `pub(super) fn certify(ctx: &Context) -> bool {`
- `crates/emit_native/src/lower/primitive_multiply.rs`: `use dartforge_frontend::ast::BinaryOp;`; `novo ou mudado: certify`; `fn certify(ctx: &Context) -> bool {`

## d12-native-inventory-3-14
- `crates/emit_native/src/natives.rs`: `pub const NATIVES: &[NativeEntry] = &[`; `mod inventory {`; `novo ou mudado: externals_of`; `novo ou mudado: named_in`
- `crates/runtime/src/output.rs`: `mod tests_vm_object_text {`

## d13-endless-loops-3-14
- `corpus/native/1007_an_endless_loop_inside_try.dart`: arquivo inteiro
- `corpus/native/1007_an_endless_loop_inside_try.expected.txt`: arquivo inteiro
- `corpus/native/531_kill_of_the_running_isolate.dart`: `void deferred(SendPort port) {`

## docs-up141
- `docs/BUGS-DART-UPSTREAM.md`: `buscas desse dia só apareceram as *issues* citadas. Buscar de novo antes de abr`; `void main() {`

## n262
- `corpus/native/34_observar_arquivos.dart`: `Future<void> main() async {`
- `corpus/native/985_watch_of_a_path_that_does_not_exist.dart`: arquivo inteiro
- `corpus/native/985_watch_of_a_path_that_does_not_exist.expected.txt`: arquivo inteiro
- `crates/differential/src/corpus.rs`: `pub fn read_header(source: &str) -> Header {`; `novo ou mudado: read_header_on`; `pub fn read_header_for(source: &str, sdk: LanguageVersion) -> Header {`; `mod tests {`; `novo ou mudado: a_header_of_a_later_sdk_on_one_system`
- `crates/emit_native/src/lower/double_identity/selected_sdk_manifest_3_14.json`: arquivo inteiro
- `native_sdk/3.14/io/file_patch.dart`: `abstract class _FileSystemWatcher {`
- `native_sdk/libraries.json`: arquivo inteiro

## docs-n262
- `docs/BUGS-DART-UPSTREAM.md`: `buscas desse dia só apareceram as *issues* citadas. Buscar de novo antes de abr`; `antes disso.`
- `docs/PENDENCIAS.md`: `definição de escopo do produto antes de implementar) · **diferença aceita**`

## accept-3-14
- `.github/workflows/proof.yml`: `jobs:`
- `README.md`: `Machine: Intel Core i3-1215U, 7.7 GB RAM, Windows 11; Dart SDK 3.6.2 (stable) an`
- `crates/cli/src/main.rs`: `fn run_compile_js(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error:`
- `crates/cli/src/pack.rs`: `pub fn run(args: &[std::ffi::OsString]) -> Outcome {`
- `crates/dev/src/lib.rs`: `impl Session {`
- `crates/differential/src/oracles.rs`: `pub struct Environment {`; `impl Environment {`
- `crates/elements/src/distribution.rs`: arquivo inteiro
- `crates/elements/src/sdk.rs`: `impl SdkVersion {`; `novo ou mudado: require_supported`; `pub struct SdkLayout {`; `impl SdkLayout {`
- `crates/emit_js/examples/emit_corpus.rs`: `fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {`
- `crates/emit_js/examples/memory_emit_js.rs`: `fn main() {`
- `crates/emit_js/src/lib.rs`: `pub fn write_with_options(`; `dart._lateTearoff = function _lateTearoff(context, immediateMethodTargetOrLabel,`; `novo ou mudado: dart_sdk_js_at`; `novo ou mudado: dart_sdk_js_name`; `novo ou mudado: dart_sdk_js_of`; `novo ou mudado: dart_sdk_js_for`; `novo ou mudado: each_sdk_has_the_runtime_of_its_version`
- `crates/emit_js/tests/basic.rs`: `fn compile_and_run(file: &Path) -> String {`
- `crates/emit_js_production/src/lib.rs`: `fn compile_own_sdk_here(`; `fn compile_here(`; `novo ou mudado: require_ddc_runtime`; `mod tests {`; `novo ou mudado: only_the_runtime_of_3_6_is_pruned`
- `crates/emit_js_production/src/main.rs`: `fn run() -> Result<(), String> {`
- `crates/emit_js_production/tests/environment_presence.rs`: `fn successive_compilations_keep_their_own_sdk_declarations() {`; `void main() {`
- `crates/emit_js_production/tests/js_runtime.rs`: `fn check(name: &str, source: &str, cases: &[(&str, &str, &str)]) {`
- `crates/emit_js_production/tests/web_number_keys.rs`: `fn integral_double_keys_print_what_dart2js_prints() {`
- `crates/emit_native/src/sdk_module.rs`: `pub(crate) fn load_overlaid_sdk(lib_dir: &Path) -> Result<SdkLayout, String> {`
- `crates/world/tests/world.rs`: `fn runtime_rules(js: &str) -> BTreeMap<String, BTreeSet<String>> {`; `fn hierarchy_matches_the_runtime() {`
- `docs/JS-PRODUCAO-SDK-PROPRIO.md`: `lá é 97% do arquivo.`
- `docs/VERSOES-LINGUAGEM.md`: `Fontes normativas, por ordem de precedência quando divergem:`; `Regras ('accepted/2.8/language-versioning/feature-specification.md'):`; `corrigido lá e vale este.`

## ci-3-14
- `.github/workflows/ci.yml`: `jobs:`
- `.github/workflows/proof.yml`: `jobs:`
- `scripts/check-sdk-3-14.sh`: arquivo inteiro
