"""Run a fixed small set of existing release-critical cases, never the full suite."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys

CASES = (
    ('core', 'failed_batch_is_atomic'),
    ('core', 'undo_redo_and_mask_paint_roundtrip'),
    ('core', 'psd_preserves_sources_and_actual_composite'),
    ('selection_system', 'selected_clear_preserves_native_samples_holes_preview_psd_and_one_step_undo'),
    ('psb', 'protocol_psb_save_open_external_conflict_and_failed_open_preserve_original_work'),
    ('file_safety', 'same_length_restored_timestamp_replacement_and_path_aliases_cannot_bypass_conflicts'),
    ('file_safety', 'failures_preserve_destination_and_work_and_successful_retention_is_bounded'),
    ('production_export', 'native_composite_presets_match_current_png_filters_depth_and_icc_without_editing'),
    ('production_export', 'lossless_webp_retains_rendered_alpha_icc_and_declares_derived_eight_bit_output'),
    ('lib', 'jpeg_xl::stream_parent::tests::actual_profile_staging_owned_mode1_worker_replay_and_isolated_decode_keep_native_samples'),
)

if sys.platform == 'darwin':
    CASES += (('lib', 'sparkle::macos::driver::native_check_has_its_own_bounded_deadline'),)

# Focused candidate checks use the same exact-name and pass-count guards.
RECHECKS_05 = (
    ('lib', 'ui::recovery::tests::desktop_files_stay_queued_through_startup_inspection_and_review'),
    ('lib', 'workspace::source_runtime::publication::tests::source_root_census_revalidates_complete_publication_members_and_refuses_same_stamp_changes'),
    ('lib', 'server::native_save::tests::full_native_backup_folder_requires_a_different_save_directory'),
    ('lib', 'workspace::source_runtime::tests::inventory_validation_reports_contention_until_the_lock_is_released'),
    ('lib', 'recovery::tests::resident_autosave_recovers_layered_native16_at_raw_channel_limit'),
    ('lib', 'engine::native::worker::duplicate_tests::duplicate_native_forest_preserves_sources_remaps_ids_and_matches_rendered_history'),
    ('lib', 'clipboard::tests::tracked_copy_pastes_large_layer_forests_and_refuses_a_replaced_copy'),
    ('lib', 'ui::tests::command_j_duplicates_all_selected_roots_in_one_undo_and_selects_copies'),
    ('lib', 'ui::layers::tests::copying_a_row_range_does_not_copy_label_text'),
    ('lib', 'compositor::tests::compiled_plan_matches_reference_for_nested_clipping_adjustments_masks_and_all_blends'),
    ('filters', 'draft_blending_changes_refresh_filtered_and_regional_pixels_at_the_same_revision'),
)
DESKTOP_05 = (
    ('lib', 'ui::tests::concurrent_frame_choices_cancel_only_the_active_import'),
    ('lib', 'ui::file_drop::tests::drops_into_two_existing_tabs_keep_independent_targets_and_undo'),
    ('lib', 'ui::layers::tests::nested_drag_destination_matches_live_native_pixels_and_shared_reservation_guards'),
    ('tree', 'multi_layer_reparent_keeps_order_previews_and_undoes_atomically'),
    ('tree', 'folder_drops_reject_cycles_and_destination_locks_in_the_shared_engine'),
    ('lib', 'ui::tests::inline_rename_double_click_uses_text_focus_and_commits_one_edit'),
    ('lib', 'ui::free_transform::tests::arrow_move_uses_document_pixels_and_free_transform_arrows_change_only_the_draft'),
    ('lib', 'ui::free_transform::tests::mask_arrow_matches_shared_move_and_undo_at_both_depths'),
    ('lib', 'ui::preview_quality::tests::native_depth_edit_previews_finish_full_size_without_mutating_source_or_history'),
)
WINDOWS_05 = (
    ('lib', 'recovery::backed::tests::native_autosave_keeps_three_versions_deduplicates_and_cleans_saved_work'),
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='Validate the selection without running tests')
    group = parser.add_mutually_exclusive_group()
    group.add_argument('--recheck-0-5', action='store_true', help='Only the platform-specific 0.5 regression checks')
    group.add_argument('--case', choices=[f'{target}:{name}' for target, name in CASES + RECHECKS_05 + WINDOWS_05 + DESKTOP_05], help='Recheck only one failed case on a repaired candidate')
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    selected = CASES
    if args.recheck_0_5:
        selected = (WINDOWS_05 if os.name == 'nt' else RECHECKS_05) + DESKTOP_05
    if args.case:
        selected = [tuple(args.case.split(':', 1))]
    assert len(set(selected)) == len(selected)
    for target, name in selected:
        if target == 'lib':
            module = name.rsplit('::', 1)[0]
            source = (root/'src'/module.replace('::', '/')).with_suffix('.rs')
            if source.name == 'tests.rs' and not source.is_file():
                source = source.parent.with_suffix('.rs')
        else:
            source = root/'tests'/f'{target}.rs'
        function = name.rsplit('::', 1)[-1]
        if not re.search(r'\bfn\s+' + re.escape(function) + r'\s*\(', source.read_text(encoding='utf-8')):
            parser.error(f'Essential case no longer exists: {target}:{name}')
    if args.check:
        print(f'Validated {len(selected)} selected cases; no tests executed.')
        return
    failures = []
    for target, name in selected:
        command = ['cargo', 'test', '--locked']
        command += ['--lib'] if target == 'lib' else ['--test', target]
        command += [name, '--', '--exact', '--test-threads=1']
        result = subprocess.run(command, cwd=root, text=True, encoding='utf-8', errors='replace', capture_output=True, env={**os.environ, 'CARGO_TERM_COLOR':'never'})
        log = result.stdout + result.stderr
        # Exact names must execute one test: a missing/ignored case is not success.
        passed = result.returncode == 0 and re.search(r'test result: ok\. 1 passed; 0 failed; 0 ignored;', log)
        print(f'{"PASS" if passed else "FAIL"} {target}:{name}', flush=True)
        if not passed:
            # Only expose a repository source location, never document contents or local paths.
            panic = re.search(r'panicked at ((?:src|tests)/[\w/.-]+\.rs:\d+:\d+)', log.replace('\\', '/'))
            if panic:
                print(f'Failure at {panic[1]}', flush=True)
            failures.append(f'{target}:{name}')
    if failures:
        raise SystemExit('Release blocked. Repair and recheck: ' + ', '.join(failures))
    print('Selected cases passed for this source only. Outstanding feature and signed-package acceptance still apply.')


if __name__ == '__main__':
    main()
