# Sourced by the scripts of this folder (port of the dart2js SSA pipeline; kept on the SSD, outside git).
export R=@ROOT@ W=@ROOT@/target/tmp-js-ssa PROOF=@ROOT@/target/tmp-js-proof
export DART_SDK=@TOOLS@/tools/dart/3.6.2/dart-sdk DARTFORGE_DART_SDK=@TOOLS@/tools/dart/3.6.2/dart-sdk
export DARTFORGE_SDK_LIB=$DART_SDK/lib CARGO_TARGET_DIR=${SSA_CARGO:-$W/cargo-a} CARGO_INCREMENTAL=0 PYTHONDONTWRITEBYTECODE=1
export PATH=@TOOLS@/tools/rea/node-v24.21.0-darwin-arm64/bin:$DART_SDK/bin:$PATH
# The SSA is off, as for a user: a script that wants it on says so.
export DARTFORGE_JSPROD_SSA=${DARTFORGE_JSPROD_SSA-0}
