#!/bin/sh
W=/Users/darwin/tmp/ardia-proptests.U8Nymx/w-rust_state_theme
P=/Users/darwin/tmp/ardia-proptests.U8Nymx/p-rust_state_theme
TH=/Users/darwin/tmp/ardia-proptests.U8Nymx/target-rust_state_theme
TP=/Users/darwin/tmp/ardia-proptests.U8Nymx/target-rust_state_theme_prefix
O=/Users/darwin/tmp/ardia-proptests.U8Nymx/probes
export CARGO_BUILD_JOBS=4
run() { name=$1; dir=$2; tgt=$3; shift 3
  (cd "$dir" && CARGO_TARGET_DIR=$tgt "$@") > $O/$name.log 2>&1; echo "rc=$?" >> $O/$name.log; }
run 7624_head $W $TH cargo test -p ardia-state --test sync_apply_retries
run 843_head $W $TH cargo test -p ardia-state --test top_app_mirror
run 939_head $W $TH cargo test -p ardia-state --lib air_traffic
run ddaf_head $W $TH cargo test -p ardia-state --test downloads
run ddaf_prop_head $W $TH cargo test -p ardia-state --test property_prefixed_profile_downloads_visible
cd $P
git checkout -q -f --detach 7624af095^ && git show 7624af095:crates/ardia-state/tests/sync_apply_retries.rs > crates/ardia-state/tests/sync_apply_retries.rs
run 7624_parent $P $TP cargo test -p ardia-state --test sync_apply_retries
git checkout -q -f --detach 843df450a^ && git show 843df450a:crates/ardia-state/tests/top_app_mirror.rs > crates/ardia-state/tests/top_app_mirror.rs
run 843_parent $P $TP cargo test -p ardia-state --test top_app_mirror
git checkout -q -f --detach 939fe9ce9^
run 939_parent $P $TP cargo test -p ardia-state --lib air_traffic
git checkout -q -f --detach ddaf94b5e^ && git show ddaf94b5e:crates/ardia-state/tests/downloads.rs > crates/ardia-state/tests/downloads.rs
run ddaf_parent $P $TP cargo test -p ardia-state --test downloads
git show c5c397eb3:crates/ardia-state/tests/property_prefixed_profile_downloads_visible.rs > crates/ardia-state/tests/property_prefixed_profile_downloads_visible.rs
run ddaf_prop_parent $P $TP cargo test -p ardia-state --test property_prefixed_profile_downloads_visible
git checkout -q -f --detach 726f1096a^ && cp $O/probe726_parent_file.rs crates/ardia-state/tests/probe726.rs
run 726_parent $P $TP cargo test -p ardia-state --test probe726
echo done > $O/all.done
