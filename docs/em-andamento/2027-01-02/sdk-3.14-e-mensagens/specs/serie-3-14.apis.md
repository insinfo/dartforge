# Série 3.14.5: cada função chamada nas linhas novas e onde está definida (main eb8cf7fec, ou o próprio diff)
| nome | definição (caminho:linha) | assinatura |
|---|---|---|
| `A` | crates/runtime/src/io_platform.rs:464 (+1) | `static A: std::sync::Mutex<Option<Vec<String>>> = std::sync::Mutex::new(None);` |
| `Class` | crates/types/src/inference/patterns/matching.rs:155 | `enum Class {` |
| `Constant` | crates/emit_native/src/hir.rs:166 | `pub enum Constant {` |
| `Constructor` | crates/frontend/src/ast.rs:518 (+2) | `pub struct Constructor {` |
| `Field` | crates/analysis/src/constructors.rs:32 (+3) | `struct Field {` |
| `Function` | crates/emit_native/src/gcmap.rs:105 (+4) | `type Function = (u32, u64, Vec<(u32, Roots)>);` |
| `Group` | crates/analysis/src/lints/regexp_vm.rs:34 (+4) | `enum Group {` |
| `Invalid` | crates/types/src/const_eval/evaluation.rs:134 | `pub struct Invalid {` |
| `Object` | crates/emit_native/src/lower/statements.rs:2012 (+1) | `const Object same = Same();` |
| `ReCase` | nova neste diff: crates/runtime/src/regexp.rs | |
| `Set` | crates/emit_native/src/llvm/roots.rs:36 (+1) | `struct Set(Vec<u64>);` |
| `a_defect_that_a_later_sdk_fixed` | nova neste diff: crates/differential/src/corpus.rs | |
| `a_header_of_a_later_sdk` | nova neste diff: crates/differential/src/corpus.rs | |
| `a_header_of_a_later_sdk_on_one_system` | nova neste diff: crates/differential/src/corpus.rs | |
| `a_list_that_fell_behind_says_what_to_add` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `a_name_that_is_not_there_is_an_error` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `a_part_may_name_its_library_by_its_package_uri` | nova neste diff: crates/elements/tests/versions.rs | |
| `accesses_extension` | crates/emit_native/src/lower/extensions.rs:116 | `pub(super) fn accesses_extension(&self, ast: &ast::Ast, e: ast::ExprId) -> bool {` |
| `add` | crates/analysis/src/lints/rules29.rs:184 (+11) | `fn add(&self, r: Ref, out: &mut HashSet<Dec>) {` |
| `an_overlay_has_what_changes_in_each_version` | nova neste diff: crates/elements/src/sdk.rs | |
| `an_unsupported_sdk_is_refused_by_its_version` | nova neste diff: crates/elements/src/sdk.rs | |
| `api_314` | nova neste diff: crates/emit_native/src/lower/simd.rs | |
| `apply` | nova neste diff: crates/elements/src/sdk.rs | |
| `arg` | crates/emit_native/src/lower/runtime_errors.rs:51 | `fn arg(args: &[(String, Operand)], i: usize) -> Operand {` |
| `args` | crates/emit_js/src/ty.rs:116 | `pub fn args(&self) -> &[Ty] {` |
| `as_bool` | crates/types/src/const_eval/value.rs:831 | `pub fn as_bool(&self) -> Option<bool> {` |
| `as_bytes` | crates/frontend/src/text.rs:122 | `pub fn as_bytes(&self) -> &[u8] {` |
| `as_str` | crates/frontend/src/text.rs:128 | `pub fn as_str(&self) -> Option<&str> {` |
| `at` | crates/emit_js/src/js.rs:56 | `pub fn at(&self, min: u8) -> std::borrow::Cow<'_, str> {` |
| `bind` | crates/runtime/src/io_sockets_unix.rs:101 (+1) | `fn bind(fd: i32, e: *const u8, n: u32) -> i32;` |
| `canonical_hash_binding` | crates/emit_native/src/lower/double_identity/selected_sdk.rs:186 | `pub(super) fn canonical_hash_binding(ctx: &Context) -> bool {` |
| `case` | nova neste diff: crates/runtime/src/regexp.rs | |
| `cases` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `certified` | crates/emit_native/src/lower/double_identity.rs:15 (+2) | `pub(super) fn certified(ctx: &Context) -> bool {` |
| `certify` | nova neste diff: crates/emit_native/src/lower/primitive_multiply.rs | |
| `cfg` | crates/emit_native/src/contracts/ssa.rs:105 | `fn cfg(&mut self) -> Result<(), ValidationFailure> {` |
| `check` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `check_selected_sources` | nova neste diff: crates/emit_native/src/lower/double_identity/tests.rs | |
| `class` | crates/emit_js/src/ty.rs:110 | `pub fn class(&self) -> Option<ClassId> {` |
| `class_name` | crates/emit_js/src/ctx.rs:2362 | `pub fn class_name(&self, c: ClassId) -> &str {` |
| `class_ref` | crates/emit_js/src/body.rs:840 | `pub fn class_ref(&self, c: ClassId) -> String {` |
| `coerce` | crates/emit_native/src/llvm/mod.rs:8477 (+1) | `fn coerce(&mut self, op: &Operand, target: Type) -> String {` |
| `compile` | nova neste diff: crates/runtime/src/regexp.rs | |
| `compile_re` | nova neste diff: crates/runtime/src/regexp.rs | |
| `compile_re_object` | nova neste diff: crates/runtime/src/regexp.rs | |
| `compile_with` | nova neste diff: crates/runtime/src/regexp.rs | |
| `composites` | crates/emit_native/src/lower/ffi.rs:864 | `pub fn composites<'c>(ctx: &'c Context) -> Option<&'c Composites> {` |
| `compound_members` | nova neste diff: crates/types/src/phase_ffi.rs | |
| `concat` | crates/emit_native/src/llvm/tests.rs:801 | `fn concat(a: ValueId, b: ValueId) -> Instruction {` |
| `copy` | crates/cli/src/pack.rs:267 | `fn copy(from: &Path, to: &Path) -> Result<(), String> {` |
| `core_fingerprint` | crates/emit_native/src/lower/double_identity/selected_sdk.rs:21 | `pub(super) fn core_fingerprint(ctx: &Context) -> Option<String> {` |
| `create` | crates/world/src/lib.rs:2840 | `pub(crate) fn create(&mut self, c: ClassId, name: &str, tearoff: bool) {` |
| `dart_bool` | crates/runtime/src/io_files.rs:158 | `fn dart_bool(b: bool) -> i64 {` |
| `dart_fixed_list` | crates/runtime/src/dart_values.rs:19 | `fn dart_fixed_list(value_list: &[i64]) -> i64 {` |
| `dart_int` | crates/runtime/src/io_files.rs:162 | `fn dart_int(i: i64) -> i64 {` |
| `dart_sdk` | crates/cli/src/pub_get/manifest.rs:630 | `pub fn dart_sdk(&self) -> &SdkConstraint {` |
| `dart_sdk_js_at` | nova neste diff: crates/emit_js/src/lib.rs | |
| `dart_sdk_js_for` | nova neste diff: crates/emit_js/src/lib.rs | |
| `dart_sdk_js_name` | nova neste diff: crates/emit_js/src/lib.rs | |
| `dart_sdk_js_of` | nova neste diff: crates/emit_js/src/lib.rs | |
| `dartforge_file_watch_destroy` | nova neste diff: crates/runtime/src/io_watcher.rs | |
| `dartforge_native_DartForge_FileSystemWatcher_events` | nova neste diff: crates/runtime/src/io_watcher.rs | |
| `dartforge_native_DartForge_regexp_compile` | nova neste diff: crates/runtime/src/regexp.rs | |
| `dartforge_native_DartForge_regexp_compile_es2025` | nova neste diff: crates/runtime/src/regexp.rs | |
| `dartforge_native_Developer_NativeRuntime_stopStreamingTimeline` | nova neste diff: crates/runtime/src/natives_developer.rs | |
| `dartforge_native_Developer_NativeRuntime_streamTimelineTo` | nova neste diff: crates/runtime/src/natives_developer.rs | |
| `dartforge_native_FileSystemWatcher_UnwatchPath` | crates/runtime/src/io_watcher.rs:231 | `pub extern "C" fn dartforge_native_FileSystemWatcher_UnwatchPath(id: i64, file_path: i64) {` |
| `dartforge_native_Timer_postTimerEvent` | nova neste diff: crates/runtime/src/natives_developer.rs | |
| `dartforge_native_TypedDataBase_memEquals` | nova neste diff: crates/runtime/src/typed_data.rs | |
| `dartforge_native_ir` | nova neste diff: crates/differential/src/oracles.rs | |
| `dartforge_native_ir_jit` | nova neste diff: crates/differential/src/oracles.rs | |
| `ddc_ext_type_function` | nova neste diff: crates/emit_js/src/extension_type.rs | |
| `decl` | crates/analysis/src/a_context.rs:92 (+6) | `fn decl(&mut self, d: ast::DeclId) {` |
| `declaration_texts` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `declarations` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `default_dart_sdk_js` | crates/emit_js/src/lib.rs:1566 | `pub fn default_dart_sdk_js() -> std::path::PathBuf {` |
| `default_sdk` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `defined_shapes` | nova neste diff: crates/emit_native/src/context.rs | |
| `detect` | crates/differential/src/oracles.rs:41 (+1) | `pub fn detect(root: PathBuf, dart_sdk_js: PathBuf, primary: bool) -> Option<OracleSdk> {` |
| `directory` | crates/elements/src/sdk_cache.rs:171 | `pub fn directory() -> PathBuf {` |
| `discover` | crates/elements/src/config.rs:230 (+1) | `pub fn discover(entry: &Path) -> Option<PathBuf> {` |
| `disjunction` | crates/runtime/src/regexp.rs:202 | `fn disjunction(&mut self) -> ReResult<ReNode> {` |
| `display` | crates/analysis/src/a_doc.rs:29 (+3) | `fn display(self) -> &'static str {` |
| `dl_api_version` | nova neste diff: crates/runtime/src/ffi_native_api.rs | |
| `drains_after_error` | nova neste diff: crates/runtime/src/isolates.rs | |
| `duplicate` | nova neste diff: crates/runtime/src/regexp.rs | |
| `e` | crates/runtime/src/regexp.rs:190 | `fn e(&self, c: char) -> bool {` |
| `each_sdk_has_the_runtime_of_its_version` | nova neste diff: crates/emit_js/src/lib.rs | |
| `eat` | crates/runtime/src/regexp.rs:193 | `fn eat(&mut self, c: char) -> bool {` |
| `emit` | crates/runtime/src/regexp.rs:1159 | `fn emit(&mut self, no: &ReNode, behind: bool) {` |
| `emit_corpus_ir` | nova neste diff: crates/differential/src/lib.rs | |
| `emit_program_ir` | nova neste diff: crates/differential/src/oracles.rs | |
| `env` | crates/types/src/inference/types.rs:23 | `pub(crate) fn env(&mut self) -> SubtypeEnv<'_> {` |
| `eprintln` | crates/runtime/src/lib.rs:43 | `macro_rules! eprintln {` |
| `equal` | crates/runtime/src/regexp.rs:909 | `fn equal(&self, a: u32, b: u32) -> bool {` |
| `equal_symbol` | nova neste diff: crates/emit_native/src/lower/records.rs | |
| `error` | nova neste diff: crates/runtime/src/regexp.rs | |
| `error_at` | crates/frontend/src/parser/mod.rs:951 | `pub(crate) fn error_at(&mut self, code: Code, span: Span, args: &[&str]) -> ParseError {` |
| `errors` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `errors_and_warnings` | crates/emit_js/tests/rejection.rs:29 | `fn errors_and_warnings(` |
| `es2025_syntax_has_the_results_of_node` | nova neste diff: crates/runtime/src/regexp.rs | |
| `event_of` | nova neste diff: crates/runtime/src/io_watcher.rs | |
| `ext_type_function` | nova neste diff: crates/emit_js/src/extension_type.rs | |
| `extension` | crates/emit_native/src/hir.rs:783 | `pub fn extension(self) -> &'static str {` |
| `externals_of` | nova neste diff: crates/emit_native/src/natives.rs | |
| `f` | crates/analysis/src/lints/rules16.rs:1742 (+2) | `fn f(` |
| `f32x4_binary` | crates/runtime/src/simd.rs:156 | `fn f32x4_binary(a: i64, b: i64, f: impl Fn(f32, f32) -> f32) -> i64 {` |
| `f64x2_binary` | crates/runtime/src/simd.rs:457 | `fn f64x2_binary(a: i64, b: i64, f: impl Fn(f64, f64) -> f64) -> i64 {` |
| `fake_sdk` | crates/elements/tests/versions.rs:14 | `fn fake_sdk(dir: &Path) -> SdkLayout {` |
| `ffi_field_accessor` | nova neste diff: crates/emit_native/src/lower/ffi.rs | |
| `ffi_member_address` | nova neste diff: crates/emit_native/src/lower/ffi.rs | |
| `field` | crates/analysis/src/non_dart/yaml.rs:79 (+8) | `pub fn field(&self, key: &str) -> Option<&Node> {` |
| `field_layout` | crates/types/src/phase_ffi.rs:568 | `fn field_layout(` |
| `field_type` | nova neste diff: crates/emit_native/src/lower/ffi.rs | |
| `fields` | crates/runtime/src/output.rs:879 | `fn fields<'a>(source: &'a str, class: &str) -> Vec<&'a str> {` |
| `finish` | crates/elements/src/generated.rs:154 | `pub fn finish(self, id: u64) -> Result<Arc<Generation>, Vec<String>> {` |
| `fixture` | crates/emit_native/src/lower/double_identity/tests.rs:3 | `fn fixture() -> PathBuf {` |
| `flag` | crates/emit_js/src/own_sdk.rs:730 (+4) | `pub fn flag(name: &str) -> Option<bool> {` |
| `flatten` | crates/emit_native/src/lower/ffi.rs:785 | `fn flatten(` |
| `floor` | crates/frontend/src/features.rs:325 | `pub fn floor() -> Self {` |
| `fmt` | nova neste diff: crates/elements/src/sdk.rs | |
| `fold` | crates/emit_native/src/optimize/constant_args.rs:428 | `pub(super) fn fold(function: &mut Function) {` |
| `for_sdk` | nova neste diff: crates/differential/src/corpus.rs | |
| `from_iter` | crates/runtime/src/hash.rs:450 (+1) | `fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {` |
| `from_string` | crates/emit_native/src/context.rs:1249 | `pub fn from_string(t: &str) -> Option<Self> {` |
| `function` | crates/elements/src/model.rs:946 | `pub fn function(&self, id: FunctionElementId) -> &FunctionElement {` |
| `function_name` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `g` | crates/emit_js/src/typed_read_guards.rs:29 | `const g = getter(o, k);` |
| `get_or_init` | crates/frontend/src/ast.rs:92 | `pub fn get_or_init<T: std::any::Any + Send + Sync>(` |
| `group_modes` | nova neste diff: crates/runtime/src/regexp.rs | |
| `has` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `has_wide` | crates/runtime/src/regexp.rs:1076 | `fn has_wide(&mut self, no: &ReNode) -> bool {` |
| `hash` | crates/elements/src/sdk_cache.rs:109 | `pub fn hash(sdk: &SdkLayout, target: &str) -> String {` |
| `id` | crates/elements/src/model.rs:19 | `macro_rules! id {` |
| `identical` | crates/analysis/src/phases.rs:32 (+4) | `fn identical(a: &Directive<'_>, b: &Directive<'_>) -> bool {` |
| `ieee_max` | nova neste diff: crates/runtime/src/simd.rs | |
| `ieee_min` | nova neste diff: crates/runtime/src/simd.rs | |
| `in_lib` | crates/elements/src/distribution.rs:41 | `pub fn in_lib(rel: &str) -> Option<PathBuf> {` |
| `in_word` | nova neste diff: crates/runtime/src/regexp.rs | |
| `inotify_mask` | crates/runtime/src/io_watcher.rs:266 | `fn inotify_mask(m: u32) -> i64 {` |
| `instance_key` | crates/emit_js/src/extension_type.rs:89 | `fn instance_key(kind: FunctionKind, name: &str) -> String {` |
| `instantiation` | crates/types/src/resolved.rs:417 | `pub fn instantiation(&self, offset: usize) -> Option<&[TypeId]> {` |
| `into_iter` | crates/runtime/src/hash.rs:475 (+4) | `fn into_iter(self) -> Self::IntoIter {` |
| `inventory` | crates/emit_native/src/natives.rs:1104 | `pub fn inventory(` |
| `is_a_helper` | nova neste diff: crates/elements/src/js_interop.rs | |
| `is_a_helpers` | nova neste diff: crates/world/src/impact.rs | |
| `is_a_type` | nova neste diff: crates/types/src/resolved.rs | |
| `is_aarch64` | crates/emit_native/src/target.rs:157 | `pub fn is_aarch64() -> bool {` |
| `is_dir` | crates/elements/src/fs_cache.rs:146 | `pub fn is_dir(path: &Path) -> bool {` |
| `is_ffi_t` | crates/types/src/phase_ffi.rs:882 | `fn is_ffi_t(&self, t: TypeId, the_name: &str) -> bool {` |
| `is_file` | crates/elements/src/fs_cache.rs:141 | `pub fn is_file(path: &Path) -> bool {` |
| `is_line_terminator` | crates/runtime/src/regexp.rs:914 | `fn is_line_terminator(c: u32) -> bool {` |
| `is_nan` | crates/emit_js/src/ssa/host.rs:282 | `fn is_nan(&self, f: FunctionElementId) -> bool {` |
| `is_null` | crates/analysis/src/lints/rules8.rs:48 (+5) | `fn is_null(a: &Ast, e: ExprId) -> bool {` |
| `is_re_word` | crates/runtime/src/regexp.rs:918 | `fn is_re_word(c: u32) -> bool {` |
| `is_simd` | crates/runtime/src/layout.rs:332 | `pub const fn is_simd(c: i32) -> bool {` |
| `is_source_library` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `is_string` | crates/emit_js/src/ctx.rs:2303 (+3) | `pub fn is_string(&self, t: &Ty) -> bool {` |
| `is_wasm` | crates/emit_native/src/target.rs:115 (+1) | `pub fn is_wasm(self) -> bool {` |
| `json` | crates/emit_native/src/contracts.rs:71 (+1) | `pub fn json(&self) -> &serde_json::Value {` |
| `keys` | crates/emit_js/src/fresh_list_append.rs:497 (+4) | `const keys = symbols(array);` |
| `known` | crates/emit_native/src/pruning/receiver_provenance/canonical_cache/tests.rs:147 | `fn known(module: &Module) -> Option<Classes> {` |
| `left` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `legacy_types` | crates/emit_js/src/filter.rs:106 | `fn legacy_types(&self) -> bool {` |
| `lex` | crates/frontend/src/lexer.rs:54 | `pub fn lex(source: &str) -> Result<Vec<Token>, Diagnostic> {` |
| `lib_of_class` | crates/emit_js/src/ctx.rs:4079 | `pub fn lib_of_class(&self, c: ClassId) -> LibraryId {` |
| `lib_var` | crates/emit_js/src/body.rs:664 (+1) | `pub fn lib_var(&self, lib: LibraryId) -> String {` |
| `library` | crates/elements/src/model.rs:934 (+1) | `pub fn library(&self, id: LibraryId) -> &Library {` |
| `library_entry` | crates/elements/src/sdk.rs:563 | `fn library_entry(` |
| `library_in_module` | crates/emit_native/src/context.rs:676 | `pub fn library_in_module(&self, lib: LibraryId) -> bool {` |
| `library_of` | nova neste diff: crates/emit_native/src/context.rs | |
| `library_since` | nova neste diff: crates/runtime/src/natives_system.rs | |
| `list` | crates/differential/src/corpus.rs:384 | `pub fn list(dir: &Path, filter: Option<&str>) -> Vec<Program> {` |
| `load` | crates/elements/src/config.rs:257 (+2) | `pub fn load(path: &Path) -> Result<Self, String> {` |
| `load_lenient` | crates/elements/src/load.rs:64 | `pub fn load_lenient(` |
| `load_native_sdk` | crates/emit_native/src/sdk_module.rs:126 | `pub fn load_native_sdk(lib_dir: &Path) -> Result<SdkLayout, String> {` |
| `load_overlaid_sdk` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `load_with_overlay` | crates/elements/src/sdk.rs:402 | `pub fn load_with_overlay(` |
| `lookup` | crates/analysis/src/lints/scope.rs:303 (+4) | `pub fn lookup(&self, name: SymbolId, pos: usize) -> Vec<&Entry> {` |
| `lower_is_a` | crates/emit_js/src/call.rs:2380 | `pub(crate) fn lower_is_a(` |
| `main` | nova neste diff: crates/elements/examples/overlay_symbols.rs | |
| `member` | crates/analysis/src/analyzer_tree.rs:1137 (+10) | `fn member(&mut self, mid: ast::MemberId) -> Option<usize> {` |
| `merge` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `merged_file` | nova neste diff: crates/elements/src/sdk.rs | |
| `messages` | crates/frontend/tests/versions.rs:16 | `fn messages(p: &Parsed) -> Vec<String> {` |
| `name` | crates/emit_js/src/body.rs:419 (+3) | `pub fn name(&self, s: SymbolId) -> &'a str {` |
| `named` | crates/analysis/src/rejection.rs:488 (+1) | `fn named(d: &Diagnostic, name: &str) -> bool {` |
| `named_in` | nova neste diff: crates/emit_native/src/natives.rs | |
| `names` | crates/analysis/src/lints/rules.rs:840 (+3) | `fn names() {` |
| `narrowed` | crates/runtime/src/regexp.rs:1086 | `fn narrowed(&mut self, no: &ReNode) -> Option<ReNode> {` |
| `native` | crates/emit_native/src/natives.rs:768 | `pub fn native(name: &str) -> Option<&'static NativeEntry> {` |
| `new_re_program` | crates/runtime/src/regexp.rs:1598 | `fn new_re_program(p: ReProgram) -> i64 {` |
| `newest_language` | nova neste diff: crates/elements/src/sdk.rs | |
| `nominal_extension_type` | crates/emit_js/src/extension_type.rs:206 | `pub(crate) fn nominal_extension_type(&self, mut t: TypeId) -> Option<Ty> {` |
| `normalize` | crates/elements/src/load.rs:1430 | `pub(crate) fn normalize(p: &Path) -> PathBuf {` |
| `numbers` | nova neste diff: crates/runtime/src/regexp.rs | |
| `of` | crates/analysis/src/rejection/analyzer_only.rs:231 (+16) | `fn of(ps: &[ast::Parameter], out: &mut Vec<Span>) {` |
| `of_lib` | nova neste diff: crates/elements/src/sdk.rs | |
| `one` | crates/runtime/src/arc_native_ports.rs:1037 (+1) | `extern "C" fn one(x: i64) -> i64 {` |
| `only_a_setter_collides` | crates/analysis/src/rejection/analyzer_only.rs:129 | `fn only_a_setter_collides(` |
| `only_the_runtime_of_3_6_is_pruned` | nova neste diff: crates/emit_js_production/src/lib.rs | |
| `open_type_parameters_keep_their_checks` | nova neste diff: crates/emit_js_production/tests/external_result_types.rs | |
| `option` | crates/runtime/src/host.rs:96 | `pub fn option(name: &str) -> Option<String> {` |
| `or_insert_with` | crates/runtime/src/hash.rs:555 | `pub fn or_insert_with(self, f: impl FnOnce() -> V) -> &'a mut V {` |
| `oracle` | crates/differential/src/oracles.rs:234 | `pub fn oracle(&self, program: &Program) -> Result<&OracleSdk, String> {` |
| `output` | crates/emit_js_production/tests/compiler_declarations.rs:7 (+2) | `fn output(command: &mut Command) -> String {` |
| `outside_range` | nova neste diff: crates/elements/src/sdk.rs | |
| `overlay` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `overlay_dir` | crates/emit_native/src/sdk_module.rs:115 | `pub fn overlay_dir() -> PathBuf {` |
| `owned` | crates/runtime/src/heap.rs:11770 | `fn owned(heap: &mut Heap, fields: usize) -> Ref {` |
| `parent` | crates/analysis/src/exit_detector.rs:26 (+3) | `fn parent(&self, n: usize) -> Option<usize> {` |
| `parse` | nova neste diff: crates/elements/src/sdk.rs | |
| `parse_at` | crates/frontend/tests/versions.rs:9 | `fn parse_at(version: (u16, u16), source: &str) -> (Parsed, Interner) {` |
| `parse_with` | crates/frontend/src/parser/expressions.rs:2577 (+1) | `fn parse_with(src: &str, in_async: bool) -> (Parser<'_, 'static>, ExprId) {` |
| `part` | crates/emit_native/src/partition.rs:497 | `pub fn part(&self, p: usize) -> String {` |
| `patches_of` | nova neste diff: crates/emit_js/src/sdk_patches.rs | |
| `path` | crates/elements/src/sdk_cache.rs:188 | `pub fn path(sdk: &SdkLayout, target: &str) -> PathBuf {` |
| `pattern_variable_name` | crates/emit_native/src/context.rs:182 | `pub fn pattern_variable_name(` |
| `pending` | crates/emit_native/src/natives.rs:194 | `const fn pending(name: &'static str) -> NativeEntry {` |
| `platform_features` | nova neste diff: crates/elements/src/sdk.rs | |
| `platform_libraries_have_the_version_of_the_sdk` | nova neste diff: crates/elements/tests/versions.rs | |
| `platform_since` | nova neste diff: crates/elements/src/model.rs | |
| `prim` | crates/emit_js/src/js.rs:50 | `pub fn prim(code: impl Into<String>) -> Js {` |
| `print` | crates/analysis/src/rejection.rs:281 (+2) | `pub fn print(&self, program: &Program) -> (usize, usize) {` |
| `println` | crates/runtime/src/lib.rs:28 | `macro_rules! println {` |
| `problems` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `program` | crates/emit_native/src/pruning.rs:2689 (+6) | `fn program(call: &str) -> String {` |
| `program_version` | crates/differential/src/oracles.rs:809 | `pub fn program_version(env: &Environment, program: &Program) -> LanguageVersion {` |
| `prop_access` | crates/emit_js/src/js.rs:439 | `pub fn prop_access(name: &str) -> String {` |
| `property` | nova neste diff: crates/runtime/src/regexp.rs | |
| `ranges` | nova neste diff: crates/runtime/src/regexp.rs | |
| `re_anchored` | nova neste diff: crates/runtime/src/regexp.rs | |
| `re_from_pattern` | nova neste diff: crates/runtime/src/regexp.rs | |
| `re_from_pattern_es2025` | nova neste diff: crates/runtime/src/regexp.rs | |
| `re_from_pattern_with` | nova neste diff: crates/runtime/src/regexp.rs | |
| `re_match` | crates/runtime/src/regexp.rs:1646 | `fn re_match(p: &ReProgram, t: crate::text::TextRef<'_>, start: usize, sticky: bool) -> bool {` |
| `read` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `read_char` | nova neste diff: crates/runtime/src/regexp.rs | |
| `read_ffi_memory` | crates/emit_native/src/lower/ffi.rs:1158 | `fn read_ffi_memory(&mut self, base: Operand, d: Operand, typ: FieldType) -> Operand {` |
| `read_header` | crates/differential/src/corpus.rs:183 | `pub fn read_header(source: &str) -> Header {` |
| `read_header_for` | nova neste diff: crates/differential/src/corpus.rs | |
| `read_header_on` | nova neste diff: crates/differential/src/corpus.rs | |
| `read_option` | crates/elements/src/sdk.rs:169 | `pub fn read_option<'a>(` |
| `reads_the_support_keys_of_both_formats` | nova neste diff: crates/elements/src/sdk.rs | |
| `reads_the_version_of_a_built_sdk_and_of_a_checkout` | nova neste diff: crates/elements/src/sdk.rs | |
| `ready_events` | nova neste diff: crates/runtime/src/io_watcher.rs | |
| `recipe` | crates/emit_js/src/body.rs:1134 (+1) | `fn recipe(` |
| `record_shapes_of` | nova neste diff: crates/emit_native/src/context.rs | |
| `reference` | nova neste diff: crates/runtime/src/regexp.rs | |
| `registration_symbol` | crates/emit_native/src/sdk_module.rs:237 | `pub fn registration_symbol(uri: &str) -> String {` |
| `report_at_the_node` | nova neste diff: crates/types/src/const_eval/verifier.rs | |
| `representation_field_trailing_comma_from_313` | nova neste diff: crates/frontend/tests/versions.rs | |
| `require_ddc_runtime` | nova neste diff: crates/emit_js_production/src/lib.rs | |
| `require_supported` | nova neste diff: crates/elements/src/sdk.rs | |
| `require_supported_sdk` | nova neste diff: crates/emit_js/src/lib.rs | |
| `resolve` | crates/analysis/src/clauses.rs:337 (+4) | `fn resolve(` |
| `resolve_re_names` | crates/runtime/src/regexp.rs:745 | `fn resolve_re_names(no: &mut ReNode, names: &[(String, usize)]) -> ReResult<()> {` |
| `results_of_type_parameters_are_checked` | nova neste diff: crates/emit_js_production/tests/external_result_types.rs | |
| `return_repr` | crates/emit_native/src/lower/members.rs:1782 | `pub fn return_repr(&self, fid: usize) -> Type {` |
| `rti` | crates/emit_js/src/body.rs:1314 | `pub fn rti(&self, t: &Ty) -> String {` |
| `run` | crates/differential/src/lib.rs:271 | `pub fn run<T>(&self, f: impl FnOnce() -> T) -> T {` |
| `runtime` | crates/emit_native/src/natives.rs:67 | `const fn runtime(name: &'static str) -> NativeEntry {` |
| `scope` | crates/emit_native/src/optimize/arc/natives.rs:289 (+2) | `pub(super) fn scope(f: &mut Function) {` |
| `sdk` | crates/emit_js_production/tests/environment_presence.rs:51 | `fn sdk() -> PathBuf {` |
| `sdk_class` | crates/emit_native/src/context.rs:715 | `pub fn sdk_class(&self, lib: &str, name: &str) -> Option<dartforge_elements::model::ClassId> {` |
| `sdk_records_of` | crates/emit_native/src/sdk_module.rs:263 | `pub fn sdk_records_of(program: &dartforge_elements::Program) -> Vec<String> {` |
| `sdk_sources_layout` | crates/emit_native/src/sdk_module.rs:89 | `pub fn sdk_sources_layout(mut sdk: SdkLayout) -> SdkLayout {` |
| `sdk_tests` | crates/emit_native/src/lib.rs:1289 | `pub(crate) fn sdk_tests() -> &'static Path {` |
| `section_of_version` | nova neste diff: crates/elements/src/sdk.rs | |
| `selected` | crates/elements/src/load.rs:2326 | `fn selected(condition: &str, sdk: &SdkLayout) -> String {` |
| `selected_manifest` | nova neste diff: crates/emit_native/src/lower/double_identity/tests.rs | |
| `selected_text` | nova neste diff: crates/emit_native/src/lower/double_identity/selected_sdk.rs | |
| `set` | crates/analysis/src/rejection.rs:639 (+12) | `fn set(decisions: crate::clauses::MixinDecisions) -> Decisions {` |
| `set_language` | nova neste diff: crates/elements/src/sdk.rs | |
| `shape_table_symbol` | nova neste diff: crates/emit_native/src/lower/sdk_source.rs | |
| `shape_unit` | nova neste diff: crates/emit_native/src/context.rs | |
| `shapes_of_the_sdk_first` | nova neste diff: crates/emit_native/src/context.rs | |
| `simd_max` | crates/runtime/src/simd.rs:79 | `fn simd_max<T: PartialOrd>(a: T, b: T) -> T {` |
| `simd_min` | crates/runtime/src/simd.rs:76 | `fn simd_min<T: PartialOrd>(a: T, b: T) -> T {` |
| `simd_of_3_14` | nova neste diff: crates/runtime/src/simd.rs | |
| `source_libraries` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `source_libraries_of` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `source_libraries_with` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `span` | crates/types/src/const_eval/evaluation.rs:303 | `pub fn span(&self, u: UnitId, e: ExprId) -> Span {` |
| `start_with_metadata` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `static_member_name` | crates/emit_js/src/body.rs:3759 | `pub fn static_member_name(name: &str) -> String {` |
| `static_member_ref` | nova neste diff: crates/emit_js/src/body.rs | |
| `store_ffi_memory` | crates/emit_native/src/lower/ffi.rs:1282 | `fn store_ffi_memory(&mut self, base: Operand, d: Operand, typ: FieldType, val: Operand) {` |
| `string_literal` | crates/emit_js/src/js.rs:119 | `pub fn string_literal(s: &str) -> String {` |
| `strings` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `success` | crates/emit_js_production/tests/static_weak_references.rs:43 (+1) | `fn success(out: &Output) {` |
| `t` | crates/analysis/src/members.rs:1347 | `fn t(c: &str, fragment: &str, m: &str) -> (String, String, String) {` |
| `t_bool` | crates/emit_js/src/ctx.rs:2238 | `pub fn t_bool(&self) -> Ty {` |
| `takes_replaces_adds_and_removes` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `tearoff` | crates/runtime/src/boxes.rs:226 | `pub fn tearoff(&mut self, code: i64) -> Ref {` |
| `test` | crates/runtime/src/regexp.rs:1029 | `fn test(&mut self, no: &ReNode) -> Option<ReTest> {` |
| `text` | crates/analysis/src/rejection/analyzer_only.rs:69 | `fn text(source: &str, span: Span) -> &str {` |
| `texts` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `the_ceiling_of_the_language_option_is_the_newest_of_the_tool_and_the_sdk` | nova neste diff: crates/elements/src/sdk.rs | |
| `the_id_table_comes_back_from_its_text` | nova neste diff: crates/emit_native/src/context.rs | |
| `the_imports_go_before_the_parts` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `the_lists_of_later_sdks_follow_our_library` | nova neste diff: crates/elements/tests/overlay_versions.rs | |
| `the_patches_of_3_14_are_of_3_14` | nova neste diff: crates/emit_js/src/sdk_patches.rs | |
| `the_rules_of_interop_of_3_14_are_those_of_dart2js` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `the_sources_of_3_14_are_the_reviewed_ones` | nova neste diff: crates/emit_native/src/lower/double_identity/tests.rs | |
| `the_verdicts_are_the_cfes` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `the_verdicts_of_3_14_are_the_cfes` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `threads_that_write_the_same_file_all_get_it` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `throw_argument_error` | crates/runtime/src/dart_values.rs:5 | `fn throw_argument_error(message: &str) {` |
| `throw_range_err` | crates/runtime/src/strings.rs:57 | `fn throw_range_err(value: i64, min: i64, max: i64, name: &str) {` |
| `throw_unsupported` | crates/runtime/src/ffi.rs:139 | `fn throw_unsupported(msg: &str) {` |
| `to_text` | crates/emit_native/src/context.rs:1237 | `pub fn to_text(&self) -> String {` |
| `trusted_sources` | crates/emit_native/src/lower/double_identity/selected_sdk.rs:138 | `pub(super) fn trusted_sources(ctx: &Context) -> bool {` |
| `typed_view` | crates/runtime/src/typed_data.rs:50 | `fn typed_view(h: i64) -> Option<crate::typed_lists::TypedRef> {` |
| `unicode_escape` | crates/runtime/src/regexp.rs:646 | `fn unicode_escape(&mut self, full: bool) -> Option<u32> {` |
| `unit` | crates/analysis/src/lints/rules29.rs:56 (+9) | `fn unit(self) -> UnitId {` |
| `units` | crates/emit_native/src/pruning/allocation_inventory/closure/stack_storage.rs:16 | `fn units(&self) -> Option<u64> {` |
| `use_function_directly` | crates/world/src/lib.rs:2810 | `fn use_function_directly(&mut self, f: FunctionElementId) {` |
| `use_sdk` | crates/emit_js/src/module.rs:65 | `pub fn use_sdk(&self, name: &str) {` |
| `v` | crates/elements/tests/versions.rs:39 | `fn v(a: u16, b: u16) -> LanguageVersion {` |
| `values` | crates/emit_js/src/ssa/fields.rs:36 (+1) | `pub(super) fn values(` |
| `variable` | crates/types/src/const_eval/citations.rs:192 | `fn variable(&mut self, program: &Program, v: VariableId) {` |
| `variable_type` | crates/emit_native/src/lower/members.rs:274 | `pub fn variable_type(ctx: &Context, vid: VariableId) -> TypeId {` |
| `version` | crates/frontend/src/features.rs:335 (+1) | `pub fn version(self) -> LanguageVersion {` |
| `version_of` | crates/elements/tests/versions.rs:30 | `fn version_of(p: &Program, excerpt: &str) -> LanguageVersion {` |
| `wait` | crates/runtime/src/io_processes.rs:97 | `fn wait(status: *mut i32) -> i32;` |
| `wasm_supports` | nova neste diff: crates/emit_native/src/sdk_module.rs | |
| `what_the_specification_forbids_is_refused` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `with` | crates/elements/src/file_mark.rs:119 (+1) | `pub fn with(stamp: FileStamp, seen: SystemTime, text: &str) -> FileMark {` |
| `with_a_large_stack` | nova neste diff: crates/emit_js/tests/rejection.rs | |
| `with_code` | crates/analysis/src/lints/rules10.rs:444 (+2) | `fn with_code(rule: &str, source: &str) -> Vec<(&'static str, String)> {` |
| `with_declarations` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `with_imports` | nova neste diff: crates/elements/src/sdk_symbols.rs | |
| `with_sdk` | nova neste diff: crates/differential/src/corpus.rs | |
| `with_sdk_context` | nova neste diff: crates/emit_native/src/lower/double_identity/tests.rs | |
| `within` | nova neste diff: crates/runtime/src/regexp.rs | |
| `words` | crates/emit_js/src/async_machine.rs:224 (+2) | `fn words(text: &str) -> impl Iterator<Item = &str> {` |
| `write_by_content` | nova neste diff: crates/elements/src/sdk_symbols.rs | |

Da biblioteca do Rust ou de outro pacote: `Alt`, `Back`, `Boundary`, `Char`, `DeferredLoadException`, `Enum`, `Extension`, `ExtensionType`, `Fn`, `FnMut`, `FnOnce`, `FunctionElementId`, `JS`, `JS_CLASS_REF`, `JS_GET_FLAG`, `JS_GET_NAME`, `LibraryId`, `Method`, `Mixin`, `Modes`, `One`, `OneByte`, `Owned`, `Property`, `RegExp`, `Save`, `Sdk`, `Seq`, `String`, `TwoByte`, `Typedef`, `Variables`, `Vector`, `__dfLoad`, `_canonicalMember`, `_checkModuleNullSafetyMode`, `_dartSymbol`, `_functionRtiToString`, `_getKind`, `_installProperties`, `_lateTearoff`, `_lookupGenericFunctionRti`, `_namedParameterAt`, `_namedParameterName`, `_onValue`, `_warn`, `a`, `added`, `all`, `and_then`, `any`, `applyMixin`, `arrayAt`, `asRti`, `asString`, `as_array`, `as_deref`, `as_object`, `as_object_mut`, `as_ref`, `as_slice`, `assert`, `assert_eq`, `binary_search_by`, `bindCall`, `bodyFunction`, `borrow`, `chain`, `checked_div`, `clone`, `cloned`, `cmp`, `collect`, `complete`, `completeError`, `contains`, `contains_key`, `copied`, `copyTheseProperties`, `count`, `createErrorWithStack`, `create_dir`, `create_dir_all`, `dartforgeRegExp`, `dedup`, `default`, `derive`, `difference`, `encode_utf16`, `ends_with`, `entry`, `enumerate`, `expect`, `extend`, `extensionSymbol`, `features`, `fetch_add`, `filter`, `filter_map`, `find`, `find_map`, `first`, `first_mut`, `format`, `from`, `fromIterable`, `from_raw_parts`, `from_ref`, `from_str`, `from_utf8_lossy`, `from_value`, `get`, `getMethodDefaultTypeArgs`, `getMethodType`, `getOwnPropertyNames`, `getOwnPropertySymbols`, `get_mut`, `handleValue`, `hasOwnProperty`, `hashCode`, `identityHashCode`, `ignored`, `include_str`, `insert`, `int4`, `into`, `into_owned`, `isGenericFunctionType`, `is_empty`, `is_err`, `is_none`, `is_none_or`, `is_ok`, `is_ok_and`, `is_sign_negative`, `is_sign_positive`, `is_some`, `is_some_and`, `iter`, `join`, `last`, `last_mut`, `leak`, `len`, `lines`, `map`, `map_err`, `map_or`, `map_or_else`, `markLoaded`, `max`, `min`, `mix`, `namedSourceName`, `new`, `next`, `not`, `nth`, `of_reference`, `ok`, `ok_or`, `ok_or_else`, `or_else`, `panic`, `peek`, `pop`, `position`, `pragma`, `push`, `push_str`, `read_dir`, `read_to_string`, `remove`, `remove_dir_all`, `remove_file`, `rename`, `replace`, `replacen`, `retain`, `rsplit_once`, `saturating_sub`, `skip`, `sort`, `sort_by_cached_key`, `sort_by_key`, `sort_unstable`, `spawn`, `splice`, `split`, `split_off`, `split_once`, `split_whitespace`, `stack_size`, `starts_with`, `strip_prefix`, `strip_suffix`, `take_while`, `tbind`, `temp_dir`, `tempdir`, `then`, `then_some`, `toString`, `to_hex`, `to_owned`, `to_path_buf`, `to_string`, `to_string_pretty`, `to_vec`, `trim`, `trim_end`, `trim_start`, `trim_start_matches`, `try_from`, `unmodifiable`, `unsafe`, `unsafeCast`, `unwrap`, `unwrap_err`, `unwrap_or`, `unwrap_or_else`, `v2f64`, `v4f32`, `var`, `var_os`, `wanted`, `windows`, `with_capacity`, `with_extension`, `write`, `writeln`, `written`, `x`, `x01`, `x010`, `x01Nb`, `x02`, `x026`, `x02O`, `x03`, `x04`, `x04r`, `x05`, `x06`, `x08C`, `x09`, `x0a`, `x0d`, `x0f4`, `x19`, `x80`, `xf1`, `zip`.
