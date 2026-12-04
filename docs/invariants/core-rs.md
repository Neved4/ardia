# Invariants: packages/core-rs (Rust cores, separate workspace, toolchain 1.100.0)

Status: partial. Only `ardia-crypto::wipe` is covered. The rest of core-rs (small_order, aes-gcm sealing, sync, import, update, shell migration, FFI crates) and packages/plugin-broker are not yet mined.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| wipe leaves every byte zero at every length 0..=512, and keeps the length | packages/core-rs/crates/ardia-crypto/src/lib.rs `wipe` | exhaustive over lengths 0..=512 (not every buffer content) + mutation-checked on the Apple branch (dropping the last byte fails the test) | packages/core-rs/crates/ardia-crypto/tests/invariants_wipe.rs `wipe_zeroes_every_byte_at_every_length_up_to_512` |

Coverage gap: this machine is Apple, so only the `apple::erase` branch of `wipe` runs here. The `zeroize` branch (non-Apple) is not exercised by this test on macOS and needs a Linux or Windows run to check.

## ardia-crypto: small-order keys and R

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| ed25519_verify never accepts a small-order public key, for any signature | packages/core-rs/crates/ardia-crypto/src/rustcrypto.rs `ed25519_verify`, src/small_order.rs | outcome test over every listed small-order encoding (both sign bits) and 3 signatures | packages/core-rs/crates/ardia-crypto/tests/invariants_small_order.rs `a_small_order_public_key_is_never_accepted` |
| ed25519_verify never accepts a small-order R | same | outcome test over every listed encoding | `a_small_order_r_is_never_accepted` |

Mutation finding: removing the explicit small-order guard in `rustcrypto.rs` does NOT fail these tests. `ed25519-dalek`'s `verify_strict` already rejects these inputs, so the guard is defence in depth. The tests check the outcome, not the guard, so they cannot show the guard itself is needed. Recorded as outcome-verified, not guard-verified.

## ardia-crypto: AES-256-GCM (RustCrypto backend)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| seal then open round-trips for many lengths and inputs | packages/core-rs/crates/ardia-crypto/src/rustcrypto.rs `aes256gcm_seal`, `aes256gcm_open` | seeded (60 inputs) | tests/invariants_aead.rs `seal_then_open_round_trips_for_many_lengths_and_inputs` |
| A flipped ciphertext or tag byte is always refused | same | exhaustive over every byte of one sealed message | `a_flipped_ciphertext_or_tag_byte_is_refused` |
| A wrong AAD, key or nonce is refused | same | unit | `a_wrong_aad_key_or_nonce_is_refused` |
| The in-place seal gives the same bytes as the one-shot seal, and leaves the prefix alone | same, `aes256gcm_seal_in_place` | seeded (40 inputs) + mutation-checked (a corrupted in-place tag fails 1 test) | `the_in_place_seal_matches_the_one_shot_seal` |
| The in-place open gives the same plaintext as the one-shot open | same, `aes256gcm_open_in_place` | seeded (40 inputs) | `the_in_place_open_matches_the_one_shot_open` |

Note: these are crate-level checks on the RustCrypto backend only. The BoringSSL backend (Chromium build) is not tested here.

## ardia-sync-core: recovery phrase

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| entropy(phrase(e)) == e for every entropy tried | packages/core-rs/crates/ardia-sync-core/src/phrase.rs `phrase`, `entropy` | seeded (500 entropies, not all 2^256) | tests/invariants_phrase.rs `phrase_then_entropy_round_trips_for_many_entropies` |
| A phrase with the wrong word count is refused with WordCount | src/phrase.rs `entropy` | unit | `a_phrase_with_the_wrong_word_count_is_refused` |
| Replacing any one word with a different word is refused | src/phrase.rs `entropy` (checksum) | exhaustive over all 24 positions for one phrase + mutation-checked (disabling the checksum fails 1 test) | `replacing_any_one_word_with_a_different_word_is_refused` |

Note: the single-word check is for one phrase. The 8-bit checksum means a random multi-word change is caught with probability about 255/256, not always, so the "always" claim is only for single-word changes on the phrase tested.

## ardia-sync-core: sync file format (SyncKeys seal / open)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A payload round-trips under its scope and file id, for lengths 0..5000 | packages/core-rs/crates/ardia-sync-core/src/keys.rs `seal`, `open` | seeded (7 lengths) | tests/invariants_seal.rs `a_payload_round_trips_under_its_scope_and_file_id` |
| A sealed file's body is padded to a multiple of PADDING (1024) | src/keys.rs `seal` | seeded (6 lengths) | `a_sealed_file_is_padded_to_the_padding_boundary` |
| Opening under a different scope or file id is refused with Authentication | src/keys.rs `open`, `associated_data` | unit + mutation-checked (dropping the scope from the AAD fails 1 test) | `opening_under_a_different_scope_or_file_id_is_refused` |
| A flipped byte anywhere after the magic is refused | src/keys.rs `open` | exhaustive over every byte of one file | `a_flipped_byte_anywhere_in_the_sealed_file_is_refused` |
| A file with the wrong magic is refused as a format error | src/keys.rs `open` | unit | `a_file_with_the_wrong_magic_is_refused_as_a_format_error` |
| Local seal round-trips under the local scope | src/keys.rs `seal_local`, `open_local` | unit | `local_seal_round_trips_under_the_local_scope` |

Note: one fixed entropy is used. The tests do not vary the key.

## ardia-sync-core: sealed passwords (SyncKeys::seal_password / open_password)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A password round-trips for its origin and username (empty, long and non-ASCII included) | packages/core-rs/crates/ardia-sync-core/src/keys.rs `seal_password`, `open_password` | unit over 4 inputs | tests/invariants_password.rs `a_password_round_trips_for_its_origin_and_username` |
| A different origin or username is refused with Authentication | src/keys.rs `password_associated_data`, `open_password` | unit + mutation-checked (dropping the username from the associated data fails 1 test) | `a_different_origin_or_username_is_refused` |
| Sealing the same password for the same site is deterministic; a different password seals differently | src/keys.rs `seal_password` (synthetic nonce) | unit | `sealing_the_same_password_for_the_same_site_is_deterministic` |

Note: determinism is a property of the chosen design (synthetic nonce), so an equal ciphertext for equal inputs is intended here and is not a leak in this scheme.

## ardia-sync-core: base32 tags and vault file names

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| base32 output has length ceil(bits/5) and uses only the 32-letter alphabet, for lengths 0..=64 | packages/core-rs/crates/ardia-sync-core/src/base32.rs `base32_encode` | exhaustive over lengths 0..=64 (seeded bytes) | tests/invariants_names.rs `base32_output_has_the_expected_length_and_alphabet` |
| A 16-byte tag encodes to TAG_LENGTH and is accepted by is_tag | src/base32.rs `base32_encode`, `is_tag` | seeded (200 inputs) | `a_16_byte_tag_encodes_to_the_fixed_tag_length_and_is_a_tag` |
| A generated file name classifies back to its id | src/vault.rs `file_name`, `classify` | unit | `a_generated_file_name_classifies_back_to_its_id` |
| A name that is not a tag is never classified as a file | src/vault.rs `classify` | unit + mutation-checked (accepting any .nns name fails 1 test) | `names_that_are_not_tags_are_never_files` |

## ardia-sync-core: base64 decoder (foundation_base64::decode)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| decode inverts the standard base64 encoder for every length 0..=64 and 8 seeded contents | packages/core-rs/crates/ardia-sync-core/src/foundation_base64.rs `decode` | exhaustive over lengths 0..=64 x 8 seeds (not all inputs) | tests/invariants_base64.rs `decode_inverts_the_standard_encoder_for_every_length_up_to_64` |
| A character outside the alphabet is refused | src/foundation_base64.rs `decode` | unit over 5 characters | `a_character_outside_the_alphabet_is_refused` |
| A single padded group with trailing text is refused (Q=Q=, QUI=A) | src/foundation_base64.rs `decode` | unit | `a_single_padded_group_with_trailing_text_is_refused` |
| A two-character tail followed by trailing text is refused (QQ=A) | src/foundation_base64.rs `decode`, the `[first, second]` branch | COUNTEREXAMPLE (ignored). decode("QQ=A") returns Some([65, 0]). Repro: `cargo test -p ardia-sync-core --test invariants_base64 -- --ignored` | `two_character_tail_with_trailing_text_is_refused` (#[ignore]) |

Cause: the two-character branch checks `only_padding(&tail[2..])` for the trailing text, but accepts tail `=A` when the trailing byte is not padding. QUI=A is refused, so the defect is limited to the two-character tail. Not fixed, per scope.

## ardia-update-core: version ordering and offers

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Version ordering is total, antisymmetric and transitive over 80 seeded versions | packages/core-rs/crates/ardia-update-core/src/version.rs `Version::cmp` | seeded, all pairs and triples of 80 versions (not all versions) | tests/invariants_version.rs `version_order_is_total_antisymmetric_and_transitive` |
| An offer is never at or below the installed version | src/version.rs `check_offer` | seeded, all pairs of 80 versions x 2 channels + mutation-checked (allowing downgrades fails 1 test) | `an_offer_is_never_at_or_below_the_installed_version` |
| A nightly is never offered on the stable channel | src/version.rs `check_offer` | seeded | `a_nightly_is_never_offered_on_the_stable_channel` |

## ardia-update-core: signed Linux manifest

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A manifest signed by the expected key is accepted and parsed | packages/core-rs/crates/ardia-update-core/src/manifest.rs `verify_linux_manifest` | unit with a generated key pair (real Ed25519 path) | tests/invariants_manifest.rs `a_manifest_signed_by_the_expected_key_is_accepted` |
| A tampered manifest is refused with Signature | src/manifest.rs `verify_linux_manifest` | unit + mutation-checked (skipping the signature check fails 2 tests) | `a_tampered_manifest_is_refused_with_a_signature_error` |
| A signature from another key is refused with Signature | same | unit + mutation-checked (same mutation) | `a_signature_from_another_key_is_refused` |
| A signature of the wrong length is refused with Signature | same | unit | `a_signature_of_the_wrong_length_is_refused` |
| A manifest over MAX_MANIFEST_BYTES is refused with TooLarge before any check | same | unit | `a_manifest_over_the_size_limit_is_refused_before_any_check` |

Note: the key pair is generated from fixed seeds in the test. The shipped LINUX_UPDATE_PUBLIC_KEY is not used here, so this checks the verification logic, not the shipped key or its provenance.

## ardia-update-core: signed Windows manifest

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A Windows manifest signed by the expected key is accepted and parsed | packages/core-rs/crates/ardia-update-core/src/windows.rs `verify_windows_manifest` | unit with a generated key pair | tests/invariants_windows.rs `a_manifest_signed_by_the_expected_key_is_accepted` |
| A tampered Windows manifest is refused with Signature | src/windows.rs `verify_windows_manifest` | unit (same signing path as the Linux test) | `a_tampered_manifest_is_refused_with_a_signature_error` |
| An update whose build is not newer than the installed build is refused with NotNewer | src/windows.rs `verify_windows_update` | unit over installed builds 4800, 4801, 9000 + mutation-checked (dropping the build check fails 1 test) | `an_update_whose_build_is_not_newer_is_refused` |

Note: as with the Linux manifest, the key pair is generated from a fixed seed. The shipped Windows update key is not exercised here.

## ardia-import-core: Netscape bookmark parser on untrusted input

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| An input over max_input_bytes is refused as TooLarge before parsing | packages/core-rs/crates/ardia-import-core/src/netscape_bookmarks.rs `netscape_bookmarks_with` | unit | tests/invariants_netscape_limits.rs `an_input_over_the_byte_limit_is_refused_before_parsing` |
| The links kept never exceed max_nodes, for 1, 4, 5, 6, 20 and 100 links | src/netscape_bookmarks.rs `Tree::reserve` | seeded over 6 counts + mutation-checked (disabling the node cap keeps 6 links against a limit of 5, fails 1 test) | `the_links_kept_never_exceed_the_node_limit` |
| A file with no links is refused as Unreadable | src/netscape_bookmarks.rs `netscape_bookmarks_with` | unit | `a_file_with_no_links_is_refused_as_unreadable` |
| A missing or oversized file is refused without parsing | same | unit | `a_missing_or_oversized_file_is_refused_without_parsing` |

Note: the limits used are small custom values (5 nodes, 4096 bytes) so the checks run fast. The default production limits are not exercised by these tests. Folder-depth enforcement is not covered by this file.

## ardia-import-core: Chromium bookmark parser (local and account JSON)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| An oversized local file is refused as TooLarge | packages/core-rs/crates/ardia-import-core/src/chromium_bookmarks.rs `ProfileFile::readable`, `chromium_bookmarks_with` | unit + mutation-checked (treating an oversized local file as empty fails 1 test) | tests/invariants_chromium_limits.rs `an_oversized_local_or_account_file_is_refused_as_too_large` (local-file half) |
| Two missing files are NotFound | src/chromium_bookmarks.rs `chromium_bookmarks_with` | unit | `two_missing_files_are_not_found` |
| Links kept across both files never exceed max_nodes (shared count) | src/chromium_bookmarks.rs `node` | seeded (counts 1, 4, 5, 6, 30 per file) | `links_kept_across_both_files_never_exceed_the_node_limit` |
| Nesting deeper than max_folder_depth is cut without an error | src/chromium_bookmarks.rs `node` | unit (20 levels, limit 3) | `nesting_deeper_than_the_folder_limit_is_cut_without_an_error` |
| COUNTEREXAMPLE: an oversized account file alone, with no local file, is refused as TooLarge | src/chromium_bookmarks.rs `chromium_bookmarks_with` (`.and_then(Result::ok)` drops the account error) | counterexample (ignored). `chromium_bookmarks_with(Missing, Oversized)` returns Ok with no bookmarks. Repro: `cargo test -p ardia-import-core --test invariants_chromium_limits -- --ignored` | `an_oversized_account_file_alone_is_refused_as_too_large` (#[ignore]) |

Cause: the account file's error is discarded with `.and_then(Result::ok)`. When the local file is missing, the function returns success with no bookmarks rather than reporting the oversized account file. The impact is that a too-large account file is silently skipped. Not fixed, per scope.

## ardia-import-core: HTML tokenizer (reached through the Netscape parser)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Parsing random markup never panics and returns a tree or Unreadable | packages/core-rs/crates/ardia-import-core/src/html.rs `Scanner::next_tag`, `text_until` | seeded (400 inputs of 1 to 300 bytes) | tests/invariants_html_robustness.rs `random_markup_never_panics_and_returns_a_defined_result` |
| Unterminated comments, unclosed tags and stray `<` do not panic | src/html.rs | unit over 5 inputs | `an_unterminated_comment_or_tag_does_not_panic` |
| A link inside an HTML comment is never imported | src/html.rs `Scanner::next_tag` (comment skip) | unit + mutation-checked (removing the comment rule imports the hidden link, fails 1 test) | `a_link_inside_a_comment_is_never_imported` |

Note: termination is checked on 400 seeded inputs, not proven for all inputs. A test generator bug (an index past the byte set) was found and fixed during this work; it was in the test, not the parser.

## ardia-import-core: WebKit timestamps (from_webkit)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A timestamp at or before the Unix epoch is refused (None) | packages/core-rs/crates/ardia-import-core/src/chromium_bookmarks.rs `from_webkit` | unit over 0, 1, epoch-1, epoch | tests/invariants_webkit_time.rs `a_timestamp_at_or_before_the_unix_epoch_is_refused` |
| A known instant converts to the exact Unix milliseconds (1 s -> 1000 ms, 1 day -> 86400000 ms) | same | unit + mutation-checked (dropping the epoch offset fails 3 tests) | `a_known_instant_converts_to_the_exact_unix_milliseconds` |
| A timestamp after the epoch is never negative | same | seeded (500 values) | `a_timestamp_after_the_epoch_is_never_negative` |
| A non-numeric timestamp is refused | same | unit over 6 strings | `a_non_numeric_timestamp_is_refused` |

Note: these are sampled checks, not proofs over all i64. The offset constant is the WebKit-to-Unix difference, checked against the known instant, not against an external reference.

## ardia-import-core: Netscape folder depth

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| The folder tree never nests deeper than max_folder_depth (folder levels, not counting links) | packages/core-rs/crates/ardia-import-core/src/netscape_bookmarks.rs `can_nest` | seeded (limits 2, 3, 5, 8 x levels 1, 4, 10, 25) + mutation-checked (removing the cap gives folder depth 5 against 2, fails 1 test) | tests/invariants_netscape_depth.rs `the_tree_never_nests_deeper_than_the_folder_limit` |
| Links under folders cut by the depth limit are still kept (not lost) | src/netscape_bookmarks.rs `folder_heading`, `open_list` (Dropped/flattened) | unit (10 levels, limit 3, at least 5 links kept) | `links_under_cut_folders_are_still_kept` |

Note: the depth bound is checked against the folder levels in the output tree. A first version of the depth helper counted link leaves and was wrong; it was corrected in the test, not in the parser. Checks use small limits, not the production default of 64.

## ardia-shell-migration: Chromium stages and exit codes

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every stage name round-trips through as_str and parse, and other names do not parse | packages/core-rs/crates/ardia-shell-migration/src/chromium.rs `ChromiumStage::as_str`, `parse` | exhaustive over the 12 stages + 7 rejected strings | tests/invariants_chromium_stages.rs `every_stage_name_round_trips_and_no_other_name_parses` |
| Stage names are distinct | same | exhaustive over 12 stages | `stage_names_are_distinct` |
| Only the four success outcomes exit 0; Failed, Refused and Busy give 1, 2, 3 | src/chromium.rs `ChromiumReport::exit_code` | exhaustive over all 7 Outcome variants + mutation-checked (treating Refused as 0 fails 2 tests) | `only_the_four_success_outcomes_exit_zero` |
| A failure, refusal or busy run never exits 0 | same | unit | `a_failure_never_exits_zero` |

Note: these check the stage names and the exit-code mapping. They do not exercise the migration itself (`migrate_chromium`), which needs a file layout and a sealer.

## ardia-shell-migration: migration CLI parser

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A run without --from-rnw is refused | packages/core-rs/crates/ardia-shell-migration/src/cli.rs `parse` | unit | tests/invariants_cli.rs `a_run_without_from_rnw_is_refused` |
| Unknown and repeated arguments are refused | src/cli.rs `parse` | unit + mutation-checked (accepting a repeated --rnw-data fails 1 test) | `unknown_and_repeated_arguments_are_refused` |
| One folder without the other is refused | src/cli.rs `parse` | unit | `one_folder_without_the_other_is_refused` |
| An empty folder argument is refused | src/cli.rs `parse` | unit | `an_empty_folder_argument_is_refused` |
| ARDIA_DATA_DIR with no explicit folders is refused | src/cli.rs `parse` | unit | `ardia_data_dir_with_no_explicit_folders_is_refused` |
| Explicit folders give a Migrate or MigrateChromium command | src/cli.rs `parse` | unit | `explicit_folders_parse_to_a_migrate_command` |

Note: hand-picked cases, one per rule, not an exhaustive search of the argument space.

## ardia-sync-core: key derivation and file ids

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| The same entropy gives the same chain tag and scope tag | packages/core-rs/crates/ardia-sync-core/src/keys.rs `SyncKeys::new`, `scope_tag` | seeded (20 entropies) | tests/invariants_keys_derive.rs `the_same_entropy_gives_the_same_chain_and_scope_tags` |
| Different entropy gives different chain tags | src/keys.rs `SyncKeys::new` | seeded (60 entropies, no collision) + mutation-checked (ignoring the entropy makes seed 2 collide, fails 1 test) | `different_entropy_gives_different_chain_tags` |
| Different scopes get different tags under one key | src/keys.rs `scope_tag` | unit over 5 names | `different_scopes_get_different_tags_under_one_key` |
| New file ids are distinct tags of TAG_LENGTH | src/keys.rs `new_file_id` | seeded (200 draws; collisions are unlikely, not impossible) | `new_file_ids_are_distinct_tags_of_the_fixed_length` |

Note: the file-id row is a sampled check of randomness, not a proof of uniqueness.

## ardia-update-core: shipped Linux update key

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| The shipped LINUX_UPDATE_PUBLIC_KEY decodes as an Ed25519 point and is not a small-order (weak) key | packages/core-rs/crates/ardia-update-core/src/manifest.rs `LINUX_UPDATE_PUBLIC_KEY` | unit + mutation-checked (replacing the shipped key with all zeros fails 1 test) | packages/core-rs/crates/ardia-update-core/tests/invariants_shipped_key.rs `the_shipped_linux_update_key_is_a_valid_non_weak_ed25519_point` |
| The shipped key rejects an all-zero signature | src/manifest.rs via ardia-crypto `ed25519_verify` | unit | `the_shipped_key_rejects_a_zero_signature` |

Not established by these checks: that the key's private half is held only by the release process, that the key is the one the release pipeline uses, or how the key was generated. A well-formed key proves the constant is usable, not that it is trusted. Those need a provenance check against the release signing setup, which is out of scope for a source-only audit.
