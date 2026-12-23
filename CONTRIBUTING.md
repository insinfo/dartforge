# Contributing to DartForge

The initial target is Dart 3.6.2, and the original code is MIT licensed.

## Code and documentation

Write all source code in English: names of files, folders, crates, packages, types,
functions and variables; comments and documentation; user-facing messages; CLI options,
environment variables and runtime ABI symbols. Only `docs/`, `PLANO.md`, `ESTADO.md` and
the `RELATORIO-*.md` reports are written in Portuguese (see `AGENTS.md`).

Use `//!` for modules and `///` directly above functions. Explain intent, contract and
relevant limitations; avoid comments that merely restate an obvious line of the
implementation.

Public APIs must have a summary, a runnable example and an `# Errors` section when they
return failures. Document preconditions and `# Panics` where applicable. Examples are
checked by `cargo test`; do not use `ignore` to hide broken examples.

The parser rejects features outside the supported subset. Any accepted syntax must keep
semantics that tests can demonstrate, including side effects, evaluation order and scopes.

## Verification

    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo test --locked --workspace --no-fail-fast -- --include-ignored
    cargo test --locked -p dartforge-cli --features native,jit --no-fail-fast -- --include-ignored
    cargo doc --locked --workspace --no-deps --document-private-items

On macOS, the repository Cargo linker selects matching LLVM LLD for archives
containing bitcode; ordinary direct links keep the system C compiler. LLVM archive and nested
response-file inspection require Python 3. Set `DARTFORGE_MACOS_SDK_ROOT` to pin a macOS SDK; otherwise the
active SDK may be replaced by an installed compatible SDK when LLVM cannot read
its stubs. See `docs/JIT.md` for toolchain selection and explicit linker overrides.

Ignored tests have additional prerequisites: Node, the Dart source SDK, resolved
corpus dependencies, and a current native compiler for builder integrations.
The default workspace command does not enable the CLI's optional native/JIT
features. Run the second test command as well to exercise native I/O, JIT
execution, memory-policy selection, generated sources and stateful reload
through the CLI. A successful zero-test executable from the default command
does not validate those feature-gated paths. The PowerShell checker runs both
commands, stopping with a failure if either command fails.
The differential oracle SDK roots must be configured separately:
`DARTFORGE_DART_SDK` points to the complete host-compatible Dart 3.6.2 SDK,
and `DARTFORGE_DART_SDK_3_13` points to a compatible Dart 3.13+ SDK for modern
cases. Each root contains `version`, `bin/dart` (`dart.exe` on Windows),
`bin/snapshots/dartdevc.dart.snapshot` and `lib/libraries.json`. A Windows SDK
copied onto macOS or Linux cannot serve as the host oracle. Neither Dart on
PATH nor `DARTFORGE_SDK_LIB` configures these two oracle roots. Run
`pwsh -File scripts/check-test-prerequisites.ps1` to check the tools and SDKs
without starting a build; `scripts/check.ps1` runs it before its checks.
The test command continues through all test executables after a failure and
still returns a failing exit status; keep the complete log when reporting it.
`DARTFORGE_COMPILER` selects that compiler; its default is
`target/release/dartforge`. For a debug compiler, build
`cargo build --locked -p dartforge-cli --features jit` and copy the executable
to `target/test-tools/dartforge` (`dartforge.exe` on Windows), creating that
directory first. Set `DARTFORGE_COMPILER` to the absolute copied path. A default
workspace test build can replace `target/debug/dartforge` with a CLI without
the native feature, so that path is not a stable external compiler for builder
tests. A compiler built in a separate target directory also avoids replacement.
Keep LLVM tools on PATH when runtime SDK
support libraries need to be built; selecting a prefix for Cargo does not add
runtime tools to the caller's PATH.
The native macro executor tests use `DARTFORGE_NATIVE_COMPILER`; set it to the
same preserved compiler when running the complete ignored-test suite.
Set `DARTFORGE_SDK_LIB` explicitly to the Dart 3.6.2 `lib/` directory as
well: SDK-overlay regression tests read this variable directly, even when
the compiler could discover the same SDK from PATH.
The Pub gzip oracle test also needs `DARTFORGE_GZIP_CORPUS`: a directory of
input files, each accompanied by `<filename>.gz` produced by `gzip.encode`
from `dart:io` on the host-compatible Dart 3.6.2 VM. Include at least one
input; empty input, repetitive data and inputs spanning multiple DEFLATE
blocks exercise different paths. The prerequisite checker requires this
corpus and checks its input/output pairs before the complete ignored-test
suite starts.

The parser Pub corpus is a separate ignored prerequisite. Set
`DARTFORGE_PUB_CORPUS` to its directory, or populate `references/pub` in the
workspace. Keep package subdirectories and their `pubspec.yaml` files: the
parser uses each package's SDK constraint to select its language version.
The prerequisite checker requires at least one `.dart` source and checks that
all enumerated sources are readable as strict UTF-8 before a full build.
This corpus is independent of `DARTFORGE_GZIP_CORPUS`.

On macOS, standalone C-link tests also need a configured C SDK. When using an
external LLVM Clang on PATH, set `SDKROOT` to an installed compatible macOS SDK
and `MACOSX_DEPLOYMENT_TARGET` to an explicit supported version for the test
process. The Cargo linker wrapper configures its own Rust-link subprocess; it
cannot change the environment inherited by Clang launched inside a test. Record
these settings with the test results. A missing `libSystem` before the native
call runs is a toolchain prerequisite failure, not ABI conformance evidence.

On PowerShell, `scripts/check.ps1` runs these checks, including ignored tests,
together and requires documentation to build without warnings. It checks that
Cargo, Dart and Node are on PATH and both oracle SDKs execute before starting; configure the native compiler
and other ignored-test prerequisites above before invoking it. CI checks behavior only: it
does not run `cargo fmt` or `cargo doc` (the project owner's decision; see the header of
`.github/workflows/ci.yml`).
The differential comparison with Dart 3.6.2 (VM, `dartdevc` and production) is
`crates/differential` (`cargo run --release -p dartforge-differential`); see
[docs/historico/ESTADO-ATE-2026-11-10.md](docs/historico/ESTADO-ATE-2026-11-10.md) §3.

## Commits

**No commit carries an AI-assistant trailer or signature.** No
`Co-Authored-By: Claude …`, `Co-authored-by: … Copilot`, `Generated with [Claude Code]`,
`🤖 Generated…` or the equivalents for Opus, Sonnet, GPT, Codex, Gemini, Cursor and the
like — not in regular commits, not in merges, not in pull request descriptions. The rule
applies to people and to agents, and overrides any attribution default of the tool.

The rule is enforced in two places:

* a local hook, once per clone: `git config core.hooksPath scripts/hooks` (rejects the commit);
* CI: the `messages` job of `ci.yml` fails when any commit in the history breaks the rule.

The checker is `scripts/no-ai-trailer.sh`.

## References

The whole `references/` folder stays ignored. Record sources and revisions in the catalog
under `docs/`, preserving the original licenses. Do not add clones to the history.

Measure performance separately from correctness. Never treat differences in SDK, backend or
flags as equivalent results, and do not turn known divergences into passes.
