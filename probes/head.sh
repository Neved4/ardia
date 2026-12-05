#!/bin/sh
W=/Users/darwin/tmp/ardia-proptests.U8Nymx/w-rust_state_theme
TH=/Users/darwin/tmp/ardia-proptests.U8Nymx/target-rust_state_theme
O=/Users/darwin/tmp/ardia-proptests.U8Nymx/probes
export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=$TH
cd $W
cargo test -p ardia-state --test sync_apply_retries > $O/7624_head.log 2>&1; echo "rc=$?" >> $O/7624_head.log
cargo test -p ardia-state --test top_app_mirror > $O/843_head.log 2>&1; echo "rc=$?" >> $O/843_head.log
cargo test -p ardia-state --lib air_traffic > $O/939_head.log 2>&1; echo "rc=$?" >> $O/939_head.log
cargo test -p ardia-state --test downloads > $O/ddaf_head.log 2>&1; echo "rc=$?" >> $O/ddaf_head.log
cargo test -p ardia-state --test property_prefixed_profile_downloads_visible > $O/ddaf_prop_head.log 2>&1; echo "rc=$?" >> $O/ddaf_prop_head.log
echo done > $O/head.done
