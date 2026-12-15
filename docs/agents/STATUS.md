# Agents' status (generated)

Written by `scripts/update-context.sh` on every commit; do not
edit by hand. The hand-written context is `docs/agents/CONTEXT.md`.

- Branch: `claude/dazzling-gauss-f5ilgt`
- Last commit before this one: `3ec015514 Request installers [exe]`
- Commits on the branch: 2862

## Last 20 commits

- `3ec015514` 2026-12-14 19:57 Claude: Request installers [exe]
- `7cd0f06c7` 2026-12-14 19:02 Claude: Commands page: export shortcuts to a file and import them back
- `a6f1fefd9` 2026-12-14 18:28 Claude: Gradient fill along a path: colours follow a curve through the object
- `fce07a400` 2026-12-14 17:13 Claude: Shape tool corner rings on again, with their boxes in Nodes and Handles
- `57ea9c2d7` 2026-12-14 16:09 Claude: Commands page: find a shortcut by pressing it
- `bab6109d4` 2026-12-14 16:04 Claude: Options get a search field: every setting by name, a click opens its page
- `10dec4cd7` 2026-12-14 15:29 Claude: Add Panel list gets a search field with a magnifier
- `8ff3f9115` 2026-12-14 15:15 Claude: Document palette row with names leads with the No Color well
- `96cc8e79d` 2026-12-14 15:06 Claude: Toolbox flyout is wide enough for each tool's name and shortcut
- `4ad29e949` 2026-12-14 13:57 Claude: Print dialog Ctrl+T picks Current page; Shift+Z shows Wireframe, Z brings the view back
- `5e13f4648` 2026-12-14 12:34 Claude: Request installers [exe]
- `c35ae313e` 2026-12-14 12:11 Claude: Options: the zoom rate, typed freely, in Tools > Zoom and in Display > Navigation
- `b56ccdb2e` 2026-12-13 22:39 Claude: CONTEXT: the v0.60.2 merge is done and published
- `30ae775d3` 2026-12-13 22:31 Claude: Thumbnailer: skip the Preview Pane and property handler setup tests, as the thumbnail one
- `32dd462c0` 2026-12-13 22:10 Claude: Menus keep 0.60.2's behaviour inside CD Draw's layout; replaced-screen tests skipped with a reason
- `b71482e02` 2026-12-13 21:44 Claude: Keep CD Draw's menus and add upstream's new commands to them; fix tests and languages after the 0.60.2 merge
- `8a6e1d3af` 2026-12-13 21:08 Claude: Merge upstream v0.60.2: tool and feature updates, CD Draw look kept, offline
- `d7eea2d62` 2026-12-13 20:32 Claude: CONTEXT: claim the upstream v0.60.2 merge
- `eecd122c8` 2026-12-12 23:18 TraceDraw Maintainers: Preview Pane: the drawing is read and drawn off the window's thread (#5735)
- `302ab9394` 2026-12-13 00:02 TraceDraw Maintainers: Options: settings unlike the usual editing start off

## Files changed in the last 10 commits

- `apps/tracedraw/lang/zh-TW.toml` (5)
- `apps/tracedraw/lang/zh-CN.toml` (5)
- `apps/tracedraw/lang/vi.toml` (5)
- `apps/tracedraw/lang/uk.toml` (5)
- `apps/tracedraw/lang/tr.toml` (5)
- `apps/tracedraw/lang/ru.toml` (5)
- `apps/tracedraw/lang/pt-BR.toml` (5)
- `apps/tracedraw/lang/pl.toml` (5)
- `apps/tracedraw/lang/nl.toml` (5)
- `apps/tracedraw/lang/lo.toml` (5)
- `apps/tracedraw/lang/ko.toml` (5)
- `apps/tracedraw/lang/ja.toml` (5)
- `apps/tracedraw/lang/it.toml` (5)
- `apps/tracedraw/lang/id.toml` (5)
- `apps/tracedraw/lang/hi.toml` (5)
- `apps/tracedraw/lang/fr.toml` (5)
- `apps/tracedraw/lang/es.toml` (5)
- `apps/tracedraw/lang/eo.toml` (5)
- `apps/tracedraw/lang/en.toml` (5)
- `apps/tracedraw/lang/de.toml` (5)
- `apps/tracedraw/lang/cs.toml` (5)
- `apps/tracedraw/lang/bn.toml` (5)
- `apps/tracedraw/lang/ar.toml` (5)
- `apps/tracedraw/src/ui/options.rs` (4)
- `docs/features.md` (2)
- `apps/tracedraw/src/ui/docker_catalog.rs` (2)
- `apps/tracedraw/src/lib.rs` (2)
- `apps/tracedraw/src/interaction.rs` (2)
- `apps/tracedraw/src/app.rs` (2)
- `docs/behavior/gradient-fill.md` (1)

## Open claims (from CONTEXT.md)

None.

## Uncommitted when generated

    M  apps/tracedraw/lang/ar.toml
    M  apps/tracedraw/lang/bn.toml
    M  apps/tracedraw/lang/cs.toml
    M  apps/tracedraw/lang/de.toml
    M  apps/tracedraw/lang/en.toml
    M  apps/tracedraw/lang/eo.toml
    M  apps/tracedraw/lang/es.toml
    M  apps/tracedraw/lang/fr.toml
    M  apps/tracedraw/lang/hi.toml
    M  apps/tracedraw/lang/id.toml
    M  apps/tracedraw/lang/it.toml
    M  apps/tracedraw/lang/ja.toml
    M  apps/tracedraw/lang/ko.toml
    M  apps/tracedraw/lang/lo.toml
    M  apps/tracedraw/lang/nl.toml
    M  apps/tracedraw/lang/pl.toml
    M  apps/tracedraw/lang/pt-BR.toml
    M  apps/tracedraw/lang/ru.toml
    M  apps/tracedraw/lang/tr.toml
    M  apps/tracedraw/lang/uk.toml
    M  apps/tracedraw/lang/vi.toml
    M  apps/tracedraw/lang/zh-CN.toml
    M  apps/tracedraw/lang/zh-TW.toml
     M apps/tracedraw/src/action_lines.rs
    M  apps/tracedraw/src/app.rs
     M apps/tracedraw/src/arrowhead_library.rs
     M apps/tracedraw/src/autocorrect.rs
     M apps/tracedraw/src/bitmap_file.rs
     M apps/tracedraw/src/blend_link.rs
     M apps/tracedraw/src/blur_bar.rs
     M apps/tracedraw/src/border_grommet.rs
     M apps/tracedraw/src/brushes.rs
     M apps/tracedraw/src/canvas.rs
     M apps/tracedraw/src/canvas_fx.rs
     M apps/tracedraw/src/clip_copy.rs
     M apps/tracedraw/src/clipboard.rs
     M apps/tracedraw/src/color_drop.rs
     M apps/tracedraw/src/color_points.rs
     M apps/tracedraw/src/color_styles.rs
     M apps/tracedraw/src/combine_files.rs
     M apps/tracedraw/src/common_shapes.rs
     M apps/tracedraw/src/connectors.rs
     M apps/tracedraw/src/contour_tool.rs
     M apps/tracedraw/src/corner_widgets.rs
     M apps/tracedraw/src/crop_tool.rs
     M apps/tracedraw/src/curves_to_text.rs
     M apps/tracedraw/src/cut_tools.rs
     M apps/tracedraw/src/defaults.rs
     M apps/tracedraw/src/dialog_preview.rs
     M apps/tracedraw/src/dimensions.rs
     M apps/tracedraw/src/documents.rs
     M apps/tracedraw/src/drag_chatter.rs
     M apps/tracedraw/src/draw_inside.rs
     M apps/tracedraw/src/drop_files.rs
     M apps/tracedraw/src/drop_menu.rs
     M apps/tracedraw/src/effect_drag_preview.rs
     M apps/tracedraw/src/embed_file.rs
     M apps/tracedraw/src/envelope_edit.rs
     M apps/tracedraw/src/export.rs
     M apps/tracedraw/src/exporting.rs
     M apps/tracedraw/src/extrude_tool.rs
     M apps/tracedraw/src/eyedropper.rs
     M apps/tracedraw/src/field_focus_tests.rs
     M apps/tracedraw/src/files.rs
     M apps/tracedraw/src/fill_path.rs
     M apps/tracedraw/src/fill_tool.rs
     M apps/tracedraw/src/fit_live.rs
     M apps/tracedraw/src/focus.rs
     M apps/tracedraw/src/font_install.rs
     M apps/tracedraw/src/freehand_reshape.rs
     M apps/tracedraw/src/fx/adjust.rs
     M apps/tracedraw/src/fx/mod.rs
     M apps/tracedraw/src/fx/texture.rs
     M apps/tracedraw/src/fx/util.rs
     M apps/tracedraw/src/gpu.rs
     M apps/tracedraw/src/grid_axis.rs
     M apps/tracedraw/src/grid_handles.rs
     M apps/tracedraw/src/guides.rs
     M apps/tracedraw/src/hang_watch.rs
    M  apps/tracedraw/src/help.rs
     M apps/tracedraw/src/help_scenes.rs
     M apps/tracedraw/src/help_shots.rs
     M apps/tracedraw/src/html_table.rs
     M apps/tracedraw/src/i18n.rs
     M apps/tracedraw/src/image_dpi.rs
     M apps/tracedraw/src/import_place.rs
     M apps/tracedraw/src/imposition.rs
     M apps/tracedraw/src/instance.rs
     M apps/tracedraw/src/interaction.rs
     M apps/tracedraw/src/interaction2.rs
     M apps/tracedraw/src/kind_nodes.rs
     M apps/tracedraw/src/knife.rs
     M apps/tracedraw/src/lib.rs
     M apps/tracedraw/src/live_fill_pick.rs
     M apps/tracedraw/src/macros.rs
     M apps/tracedraw/src/master_pages.rs
     M apps/tracedraw/src/math_expr.rs
     M apps/tracedraw/src/math_paste.rs
     M apps/tracedraw/src/math_shapes.rs
     M apps/tracedraw/src/math_shapes_tests.rs
     M apps/tracedraw/src/media.rs
     M apps/tracedraw/src/mixed.rs
     M apps/tracedraw/src/mockup.rs
     M apps/tracedraw/src/mockup_gen_tests.rs
     M apps/tracedraw/src/mockup_photos.rs
     M apps/tracedraw/src/multipage.rs
     M apps/tracedraw/src/native_splash.rs
     M apps/tracedraw/src/new_document.rs
     M apps/tracedraw/src/node_edit.rs
     M apps/tracedraw/src/number_texts.rs
     M apps/tracedraw/src/object_clone.rs
     M apps/tracedraw/src/opening.rs
     M apps/tracedraw/src/ops.rs
     M apps/tracedraw/src/ops2.rs
     M apps/tracedraw/src/outline_presets.rs
     M apps/tracedraw/src/page_batch.rs
     M apps/tracedraw/src/palette.rs
     M apps/tracedraw/src/palette_gen.rs
     M apps/tracedraw/src/path_pattern_app.rs
     M apps/tracedraw/src/pattern_fill_tool.rs
     M apps/tracedraw/src/perspective_draw.rs
     M apps/tracedraw/src/pick_drag_tests.rs
     M apps/tracedraw/src/picture_plates.rs
     M apps/tracedraw/src/pins.rs
     M apps/tracedraw/src/pixel_actions.rs
     M apps/tracedraw/src/pixel_brush.rs
     M apps/tracedraw/src/pixel_edit.rs
     M apps/tracedraw/src/pixel_edit_app.rs
     M apps/tracedraw/src/pixel_files.rs
     M apps/tracedraw/src/pixel_fill.rs
     M apps/tracedraw/src/pixel_history.rs
     M apps/tracedraw/src/pixel_keep.rs
     M apps/tracedraw/src/pixel_light.rs
     M apps/tracedraw/src/pixel_ops.rs
     M apps/tracedraw/src/pixel_panels.rs
     M apps/tracedraw/src/pixel_quad.rs
     M apps/tracedraw/src/pixel_spray.rs
     M apps/tracedraw/src/pixel_style.rs
     M apps/tracedraw/src/pixel_text.rs
     M apps/tracedraw/src/pixel_view.rs
     M apps/tracedraw/src/pixel_warp.rs
     M apps/tracedraw/src/plugins.rs
     M apps/tracedraw/src/preflight.rs
     M apps/tracedraw/src/prefs.rs
     M apps/tracedraw/src/print_layout.rs
     M apps/tracedraw/src/print_merge.rs
     M apps/tracedraw/src/printers.rs
     M apps/tracedraw/src/qr.rs
     M apps/tracedraw/src/quick_cmds.rs
     M apps/tracedraw/src/quick_commands.rs
     M apps/tracedraw/src/quick_curves_tests.rs
     M apps/tracedraw/src/raster.rs
     M apps/tracedraw/src/requests_1211_tests.rs
     M apps/tracedraw/src/resample.rs
     M apps/tracedraw/src/rotate_lines.rs
     M apps/tracedraw/src/saving.rs
     M apps/tracedraw/src/screen_sample.rs
     M apps/tracedraw/src/scripting.rs
     M apps/tracedraw/src/scripting/extra.rs
     M apps/tracedraw/src/scripting/extra_tests.rs
     M apps/tracedraw/src/scripting/vba_files.rs
     M apps/tracedraw/src/scripting/vba_run.rs
     M apps/tracedraw/src/scripting/vg.rs
     M apps/tracedraw/src/scripting/vg_tests.rs
     M apps/tracedraw/src/segment_delete.rs
     M apps/tracedraw/src/select_region.rs
     M apps/tracedraw/src/select_similar.rs
    M  apps/tracedraw/src/settings.rs
     M apps/tracedraw/src/shadow_tool.rs
     M apps/tracedraw/src/shape_builder.rs
     M apps/tracedraw/src/shape_gen.rs
     M apps/tracedraw/src/shape_gen_curves.rs
     M apps/tracedraw/src/shape_gen_knots.rs
     M apps/tracedraw/src/shape_gen_pack.rs
     M apps/tracedraw/src/shape_gen_tool.rs
     M apps/tracedraw/src/shape_tool.rs
     M apps/tracedraw/src/shaping_tests.rs
     M apps/tracedraw/src/shelf.rs
     M apps/tracedraw/src/shortcuts.rs
     M apps/tracedraw/src/shortcuts_file.rs
     M apps/tracedraw/src/slices.rs
     M apps/tracedraw/src/small_requests_tests.rs
     M apps/tracedraw/src/snap.rs
     M apps/tracedraw/src/splash.rs
     M apps/tracedraw/src/spreadsheet_editor.rs
     M apps/tracedraw/src/spreadsheet_import.rs
     M apps/tracedraw/src/startup_log.rs
     M apps/tracedraw/src/styles.rs
     M apps/tracedraw/src/symmetry_edit.rs
     M apps/tracedraw/src/tab_ruler.rs
     M apps/tracedraw/src/table_clipboard.rs
     M apps/tracedraw/src/table_external.rs
     M apps/tracedraw/src/table_graphics.rs
     M apps/tracedraw/src/table_parts.rs
     M apps/tracedraw/src/table_shapes.rs
     M apps/tracedraw/src/table_templates.rs
     M apps/tracedraw/src/table_tool.rs
     M apps/tracedraw/src/text_curve.rs
     M apps/tracedraw/src/text_editing.rs
     M apps/tracedraw/src/text_effect_tests.rs
     M apps/tracedraw/src/text_frames.rs
     M apps/tracedraw/src/text_height.rs
     M apps/tracedraw/src/text_nodes.rs
     M apps/tracedraw/src/text_path.rs
     M apps/tracedraw/src/textflow.rs
     M apps/tracedraw/src/theme.rs
     M apps/tracedraw/src/thumbnails.rs
     M apps/tracedraw/src/time_tracker.rs
     M apps/tracedraw/src/tiny_text_strips_tests.rs
     M apps/tracedraw/src/tools2.rs
     M apps/tracedraw/src/trace.rs
     M apps/tracedraw/src/trace_bench.rs
     M apps/tracedraw/src/trace_fine.rs
     M apps/tracedraw/src/trace_native.rs
     M apps/tracedraw/src/trace_smooth.rs
     M apps/tracedraw/src/trace_text.rs
     M apps/tracedraw/src/trace_text/vector.rs
     M apps/tracedraw/src/tracecut_cut.rs
     M apps/tracedraw/src/tracecut_nest.rs
     M apps/tracedraw/src/tracecut_queue.rs
     M apps/tracedraw/src/tracecut_send.rs
     M apps/tracedraw/src/ui/align_docker.rs
     M apps/tracedraw/src/ui/arrowhead_editor.rs
     M apps/tracedraw/src/ui/bar_items.rs
     M apps/tracedraw/src/ui/barcode_wizard.rs
     M apps/tracedraw/src/ui/bars.rs
     M apps/tracedraw/src/ui/before_after.rs
     M apps/tracedraw/src/ui/benchmark.rs
     M apps/tracedraw/src/ui/bitmap_dialogs.rs
     M apps/tracedraw/src/ui/brush_bars.rs
     M apps/tracedraw/src/ui/btn_icons.rs
     M apps/tracedraw/src/ui/calendar.rs
     M apps/tracedraw/src/ui/callout_bar.rs
     M apps/tracedraw/src/ui/chrome.rs
     M apps/tracedraw/src/ui/clip_bar.rs
     M apps/tracedraw/src/ui/collage.rs
     M apps/tracedraw/src/ui/color_docker.rs
    A  apps/tracedraw/src/ui/color_hub.rs
     M apps/tracedraw/src/ui/color_management.rs
     M apps/tracedraw/src/ui/color_picker.rs
     M apps/tracedraw/src/ui/color_styles_docker.rs
     M apps/tracedraw/src/ui/command_search.rs
     M apps/tracedraw/src/ui/comments_docker.rs
     M apps/tracedraw/src/ui/connector_bar.rs
     M apps/tracedraw/src/ui/contact_sheet.rs
     M apps/tracedraw/src/ui/context.rs
     M apps/tracedraw/src/ui/context_menu_branches.rs
     M apps/tracedraw/src/ui/context_menu_editor.rs
     M apps/tracedraw/src/ui/context_menus.rs
     M apps/tracedraw/src/ui/contour_bar.rs
     M apps/tracedraw/src/ui/coords_docker.rs
     M apps/tracedraw/src/ui/crop_bar.rs
     M apps/tracedraw/src/ui/cursors.rs
     M apps/tracedraw/src/ui/dialogs.rs
     M apps/tracedraw/src/ui/dimension_bar.rs
     M apps/tracedraw/src/ui/distort_bar.rs
    M  apps/tracedraw/src/ui/docker_catalog.rs
     M apps/tracedraw/src/ui/docker_form.rs
    M  apps/tracedraw/src/ui/dockers.rs
    M  apps/tracedraw/src/ui/dockers2.rs
     M apps/tracedraw/src/ui/drawing_bars.rs
     M apps/tracedraw/src/ui/edit_fill.rs
     M apps/tracedraw/src/ui/effect_bars.rs
     M apps/tracedraw/src/ui/effect_dialog.rs
     M apps/tracedraw/src/ui/effects_docker.rs
     M apps/tracedraw/src/ui/export_docker.rs
     M apps/tracedraw/src/ui/extrude_bar.rs
     M apps/tracedraw/src/ui/field.rs
     M apps/tracedraw/src/ui/fill_gallery.rs
     M apps/tracedraw/src/ui/fill_tool_bars.rs
     M apps/tracedraw/src/ui/font_list.rs
     M apps/tracedraw/src/ui/font_manager.rs
     M apps/tracedraw/src/ui/font_size_popup.rs
     M apps/tracedraw/src/ui/formula_dialog.rs
     M apps/tracedraw/src/ui/frame_gen_docker.rs
     M apps/tracedraw/src/ui/fx_panel.rs
     M apps/tracedraw/src/ui/glyphs_docker.rs
     M apps/tracedraw/src/ui/grid_docker.rs
     M apps/tracedraw/src/ui/help_strip.rs
     M apps/tracedraw/src/ui/hint_pics.rs
     M apps/tracedraw/src/ui/hints.rs
     M apps/tracedraw/src/ui/hover_open.rs
     M apps/tracedraw/src/ui/icons.rs
     M apps/tracedraw/src/ui/icons_cd.rs
     M apps/tracedraw/src/ui/impact.rs
     M apps/tracedraw/src/ui/keynav.rs
     M apps/tracedraw/src/ui/lab_dialog.rs
     M apps/tracedraw/src/ui/layer_effects.rs
     M apps/tracedraw/src/ui/layout_options.rs
     M apps/tracedraw/src/ui/line_style.rs
     M apps/tracedraw/src/ui/macros_ui.rs
     M apps/tracedraw/src/ui/math_shapes_docker.rs
     M apps/tracedraw/src/ui/menu_glyphs.rs
    M  apps/tracedraw/src/ui/menus.rs
     M apps/tracedraw/src/ui/missing_fonts.rs
     M apps/tracedraw/src/ui/mockup_docker.rs
    M  apps/tracedraw/src/ui/mod.rs
     M apps/tracedraw/src/ui/objects_docker.rs
     M apps/tracedraw/src/ui/opentype_popup.rs
     M apps/tracedraw/src/ui/options.rs
     M apps/tracedraw/src/ui/options_global.rs
     M apps/tracedraw/src/ui/outline_pen.rs
     M apps/tracedraw/src/ui/overflow.rs
     M apps/tracedraw/src/ui/package_dialog.rs
     M apps/tracedraw/src/ui/palette.rs
     M apps/tracedraw/src/ui/palette_bars.rs
     M apps/tracedraw/src/ui/palette_editor.rs
     M apps/tracedraw/src/ui/palette_gen_docker.rs
     M apps/tracedraw/src/ui/palette_manager.rs
     M apps/tracedraw/src/ui/panel_layout_tests.rs
     M apps/tracedraw/src/ui/path_pattern_docker.rs
     M apps/tracedraw/src/ui/pdf_import_dialog.rs
     M apps/tracedraw/src/ui/pins_dialog.rs
     M apps/tracedraw/src/ui/pixel_bar.rs
     M apps/tracedraw/src/ui/pixel_brush_ui.rs
     M apps/tracedraw/src/ui/pixel_canvas.rs
     M apps/tracedraw/src/ui/pixel_cmds.rs
     M apps/tracedraw/src/ui/pixel_icons.rs
     M apps/tracedraw/src/ui/pixel_layers.rs
     M apps/tracedraw/src/ui/pixel_lights.rs
     M apps/tracedraw/src/ui/pixel_lotc.rs
     M apps/tracedraw/src/ui/pixel_menu_icons.rs
     M apps/tracedraw/src/ui/pixel_mode.rs
     M apps/tracedraw/src/ui/pixel_styles.rs
     M apps/tracedraw/src/ui/preflight_dialog.rs
     M apps/tracedraw/src/ui/preview.rs
     M apps/tracedraw/src/ui/preview_tests.rs
     M apps/tracedraw/src/ui/print_merge_docker.rs
     M apps/tracedraw/src/ui/print_preview.rs
     M apps/tracedraw/src/ui/propbar.rs
     M apps/tracedraw/src/ui/properties_classic.rs
     M apps/tracedraw/src/ui/publish_pdf.rs
     M apps/tracedraw/src/ui/quick_export_docker.rs
     M apps/tracedraw/src/ui/recolor.rs
     M apps/tracedraw/src/ui/replace_color.rs
     M apps/tracedraw/src/ui/rulers.rs
     M apps/tracedraw/src/ui/save_as.rs
     M apps/tracedraw/src/ui/select_same_docker.rs
     M apps/tracedraw/src/ui/serials.rs
     M apps/tracedraw/src/ui/shape3d_docker.rs
     M apps/tracedraw/src/ui/shape_gen_docker.rs
     M apps/tracedraw/src/ui/shelf_docker.rs
     M apps/tracedraw/src/ui/simple.rs
     M apps/tracedraw/src/ui/sizes.rs
     M apps/tracedraw/src/ui/status.rs
     M apps/tracedraw/src/ui/straighten_dialog.rs
     M apps/tracedraw/src/ui/symbol_scatter_docker.rs
     M apps/tracedraw/src/ui/table_bar.rs
     M apps/tracedraw/src/ui/tabs.rs
     M apps/tracedraw/src/ui/text_bar.rs
     M apps/tracedraw/src/ui/text_docker.rs
     M apps/tracedraw/src/ui/text_field_menu.rs
     M apps/tracedraw/src/ui/text_path_bar.rs
     M apps/tracedraw/src/ui/time_tracker.rs
     M apps/tracedraw/src/ui/toolbar.rs
     M apps/tracedraw/src/ui/toolbox.rs
     M apps/tracedraw/src/ui/trace_dialog.rs
     M apps/tracedraw/src/ui/tracecut.rs
     M apps/tracedraw/src/ui/tracecut_cut.rs
     M apps/tracedraw/src/ui/tracecut_nest.rs
     M apps/tracedraw/src/ui/transform_docker.rs
     M apps/tracedraw/src/ui/transparency_docker.rs
     M apps/tracedraw/src/ui/vector_mosaic_docker.rs
     M apps/tracedraw/src/ui/welcome.rs
     M apps/tracedraw/src/ui/window_bars.rs
     M apps/tracedraw/src/ui/workflow.rs
     M apps/tracedraw/src/ui/writing_tools.rs
     M apps/tracedraw/src/underbase.rs
     M apps/tracedraw/src/upscale_job.rs
     M apps/tracedraw/src/upscale_simple.rs
     M apps/tracedraw/src/variable_outline.rs
     M apps/tracedraw/src/vector_mosaic.rs
     M apps/tracedraw/src/view.rs
     M apps/tracedraw/src/view_motion.rs
     M apps/tracedraw/src/view_steps.rs
     M apps/tracedraw/src/win_print.rs
     M apps/tracedraw/src/window_buttons.rs
     M apps/tracedraw/src/window_drop.rs
     M apps/tracedraw/src/workspace_file.rs
    M  docs/agents/CONTEXT.md
    M  docs/features.md
     M vendor/eframe/src/native/app_bundle.rs
    ?? docs/agents/STATUS.md.tmp
