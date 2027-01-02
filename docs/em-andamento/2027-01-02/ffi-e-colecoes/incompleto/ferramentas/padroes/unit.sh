# The unit test of FE168 on the published commit e1afee684
cd "$(dirname "$0")/../../base5/tmain"; export PATH=/Volumes/DISK/tools/rust/cargo/bin:$PATH CARGO_TARGET_DIR=$PWD/../tmain-target
git log --oneline -1; cargo test -j 4 -p "$(sed -n 's/^name = "\(.*\)"/\1/p' crates/frontend/Cargo.toml | head -1)" --lib a_type_and_a_name_before_any_token 2>&1 | tail -15
