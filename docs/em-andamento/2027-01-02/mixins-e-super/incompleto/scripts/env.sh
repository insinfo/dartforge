export HU=/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt
. /Volumes/ssd_dock/tools/env.zsh 2>/dev/null
export RUSTUP_HOME=/Volumes/ssd_dock/tools/rust/rustup CARGO_HOME=/Volumes/ssd_dock/tools/rust/cargo CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$HU/cargo
export D362=/Volumes/ssd_dock/tools/dart/3.6.2/dart-sdk D314=/Volumes/ssd_dock/tools/dart/3.14.5/dart-sdk
export DART_SDK=$D362 DARTFORGE_DART_SDK=$D362 DARTFORGE_SDK_LIB=$D362/lib PYTHONDONTWRITEBYTECODE=1
export LLVM_SYS_221_PREFIX=/Volumes/ssd_dock/llvm/LLVM-22.1.8-macOS-ARM64 DARTFORGE_LLVM_DIR=/Volumes/ssd_dock/llvm/LLVM-22.1.8-macOS-ARM64
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 DARTFORGE_HEAP_MAX_MB=256 TMPDIR=$HU/tmp
export PATH=/Volumes/ssd_dock/tools/rea/node-v24.21.0-darwin-arm64/bin:/Volumes/ssd_dock/tools/rust/cargo/bin:$D362/bin:$PATH
export CARGO_INCREMENTAL=0
