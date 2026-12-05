#!/bin/sh
W=/Users/darwin/tmp/ardia-proptests.U8Nymx/w-rust_state_theme
P=/Users/darwin/tmp/ardia-proptests.U8Nymx/p-rust_state_theme
TP=/Users/darwin/tmp/ardia-proptests.U8Nymx/target-rust_state_theme_prefix
O=/Users/darwin/tmp/ardia-proptests.U8Nymx/probes
export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=$TP
cd $P
git checkout -q -f --detach 7624af095^
git show 7624af095:crates/ardia-state/tests/sync_apply_retries.rs > crates/ardia-state/tests/sync_apply_retries.rs
cargo test -p ardia-state --test sync_apply_retries > $O/7624_parent.log 2>&1; echo "rc=$?" >> $O/7624_parent.log
git checkout -q -f --detach 843df450a^
git show 843df450a:crates/ardia-state/tests/top_app_mirror.rs > crates/ardia-state/tests/top_app_mirror.rs
cargo test -p ardia-state --test top_app_mirror > $O/843_parent.log 2>&1; echo "rc=$?" >> $O/843_parent.log
git checkout -q -f --detach 939fe9ce9^
cargo test -p ardia-state --lib air_traffic > $O/939_parent.log 2>&1; echo "rc=$?" >> $O/939_parent.log
git checkout -q -f --detach ddaf94b5e^
git show ddaf94b5e:crates/ardia-state/tests/downloads.rs > crates/ardia-state/tests/downloads.rs
cargo test -p ardia-state --test downloads > $O/ddaf_parent.log 2>&1; echo "rc=$?" >> $O/ddaf_parent.log
git show c5c397eb3:crates/ardia-state/tests/property_prefixed_profile_downloads_visible.rs > crates/ardia-state/tests/property_prefixed_profile_downloads_visible.rs
cargo test -p ardia-state --test property_prefixed_profile_downloads_visible > $O/ddaf_prop_parent.log 2>&1; echo "rc=$?" >> $O/ddaf_prop_parent.log
git checkout -q -f --detach 726f1096a^
cp $O/probe726_parent_file.rs crates/ardia-state/tests/probe726.rs
cargo test -p ardia-state --test probe726 > $O/726_parent.log 2>&1; echo "rc=$?" >> $O/726_parent.log
git checkout -q -f --detach 4a08b7c31^
cargo test -p ardia-state --lib > $O/4a_parent_lib.log 2>&1; echo "rc=$?" >> $O/4a_parent_lib.log
echo done > $O/parent.done
