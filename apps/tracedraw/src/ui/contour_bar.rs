//! The Contour tool's property bar and the controls it shares with the
//! Contour panel: To centre, Inside, Outside; steps and offset; the
//! corners; the colour direction and the last step's fill and outline
//! colours; the object and colour accelerations. They show the selected
//! contour and edit the selected contours live.

use crate::ui::btn_icons::IconUi;
use crate::app::App;
use crate::contour_tool::{blend_key, join_key, ContourDirection};
use crate::i18n::tr;
use crate::theme::Tokens;
use crate::ui::field::NumField;
use crate::ui::fill_tool_bars::{color_pick, color_pick_w};
use crate::ui::propbar::sep;
use crate::ui::tips::RichTip;
use egui::Ui;
use tracedraw_core::shaping::Join;

fn dim(ui: &mut Ui, text: String) {
    ui.label(
        egui::RichText::new(text)
            .color(Tokens::text_dim())
            .size(11.0),
    );
}

/// An acceleration slider, -100 to 100 %.
fn accel(ui: &mut Ui, key: &str, v: &mut f64) -> bool {
    let mut p = (*v * 100.0).round() as i32;
    let r = crate::ui::toolbar::dim_labelled(ui, key, |ui| {
        ui.add(crate::ui::Slider::new(&mut p, -100..=100).suffix(" %"))
    });
    if r.changed() {
        *v = p as f64 / 100.0;
    }
    r.changed()
}

/// A section of the Corel docker: a visible rule, the bold title, then
/// the rows. The shared docker_form rule is too faint to read on a dark
/// panel; Corel's line is subtle but clear.
fn corel_section(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 1.0),
        egui::Sense::hover(),
    );
    ui.painter().hline(
        rect.x_range(),
        rect.min.y,
        egui::Stroke::new(1.0, egui::Color32::from_gray(96)),
    );
    ui.add_space(3.0);
    ui.label(egui::RichText::new(title).strong());
    ui.add_space(3.0);
}

/// A Corel row: the label right-aligned in a shared column, the control
/// flush after it, the whole block centred in the panel — so the Steps
/// and Offset boxes (and the swatches) align exactly, as in Corel.
fn corel_row<R>(
    ui: &mut Ui,
    label: &str,
    col_w: f32,
    control_w: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let block = col_w + 2.0 + control_w;
    let pad = ((ui.available_width() - block) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        // The label right-aligned in its column, so the controls after
        // it line up exactly whatever the label's width.
        ui.allocate_ui_with_layout(
            egui::vec2(col_w, ui.text_style_height(&egui::TextStyle::Body)),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.label(label);
            },
        );
        ui.add_space(2.0);
        add(ui)
    })
    .inner
}

/// The width of a label in the panel's font.
fn label_w(ui: &mut Ui, s: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(s.to_string(), egui::FontId::default(), egui::Color32::WHITE)
        .rect
        .width()
}

/// The Contour docker's panel, laid out as the Corel docker: a
/// "Contour alignment" section with the direction buttons and the Steps
/// and Offset spinners beside them, a "Corner" section of three buttons,
/// a "Color blend" section of three buttons over the Outline and Fill
/// swatches, an "Acceleration" section with the two sliders and the Link
/// acceleration checkbox, and a single Apply. The property bar keeps its
/// own compact rows.
pub fn contour_docker(app: &mut App, ui: &mut Ui) {
    use crate::ui::docker_form;
    use crate::ui::outline_pen::Pic;
    app.sync_contour_settings();
    let focus_before = ui.memory(|m| m.focused());
    let palette = app.palette.clone();
    let mut s = app.contour;
    let mut changed = false;
    // An even rhythm between the rows, as the Corel docker keeps.
    ui.spacing_mut().item_spacing.y = 6.0;
    docker_form::begin_page(ui);

    corel_section(ui, &tr("docker.contour_alignment"));
    ui.horizontal(|ui| {
        for d in ContourDirection::ALL {
            if ui
                .iselectable(s.direction == d, d.key())
                .rich_tip(crate::ui::tips::keyed(d.key()))
                .clicked()
                && s.direction != d
            {
                s.direction = d;
                changed = true;
            }
        }
    });
    // Steps and Offset, one above the other, centred, as Corel stacks
    // them — a little air below the direction buttons, one shared label
    // column, and boxes of one width so they align exactly.
    ui.add_space(8.0);
    let steps_col = label_w(ui, &tr("docker.steps"))
        .max(label_w(ui, &tr("docker.offset")))
        + 6.0;
    corel_row(ui, &tr("docker.steps"), steps_col, 76.0, |ui| {
        let mut n = s.steps as f64;
        if ui
            .add(
                NumField::new(&mut n)
                    .range(1.0..=999.0)
                    .length_decimals(0)
                    .width(76.0),
            )
            .rich_tip(crate::ui::tips::keyed("docker.contour_steps_tip"))
            .changed()
        {
            s.steps = n.round().clamp(1.0, 999.0) as u32;
            changed = true;
        }
    });
    corel_row(ui, &tr("docker.offset"), steps_col, 76.0, |ui| {
        let mut o = app.units.world_from_mm(s.offset);
        if ui
            .add(
                NumField::new(&mut o)
                    .range(0.0..=app.units.world_from_mm(1000.0))
                    .length_decimals(app.settings.precision.min(10) as usize)
                    .unit_mm(app.units.world_to_mm(1.0))
                    .length_step(app.units.world_to_mm(1.0))
                    .suffix(format!(" {}", app.units.short()))
                    .width(76.0),
            )
            .rich_tip(crate::ui::tips::keyed("docker.contour_offset_tip"))
            .changed()
        {
            s.offset = app.units.world_to_mm(o);
            changed = true;
        }
    });

    corel_section(ui, &tr("docker.corner"));
    ui.horizontal(|ui| {
        for (j, pic, key) in [
            (Join::Miter, Pic::JoinMiter, "docker.join_miter"),
            (Join::Round, Pic::JoinRound, "docker.join_round"),
            (Join::Bevel, Pic::JoinBevel, "docker.join_bevel"),
        ] {
            if crate::ui::outline_pen::pic_button_tipped(ui, pic, s.corners == j, true, &tr(key))
                && s.corners != j
            {
                s.corners = j;
                changed = true;
            }
        }
    });

    corel_section(ui, &tr("docker.color_blend"));
    ui.horizontal(|ui| {
        for b in 0..3u8 {
            if ui
                .selectable_label(s.color_blend == b, tr(blend_key(b)))
                .rich_tip(crate::ui::tips::pair(blend_key(b), "docker.blend_direction_tip"))
                .clicked()
                && s.color_blend != b
            {
                s.color_blend = b;
                changed = true;
            }
        }
    });
    // Corel stacks the Outline and Fill swatches, centred. The third
    // swatch — the end colour of a fountain fill (#1265) — shows only
    // when a fountain-filled object is selected.
    let fountain = app
        .selected_shapes()
        .iter()
        .any(|sh| matches!(sh.fill, tracedraw_core::Fill::Fountain(_)));
    // Corel's swatches: one width, labels right-aligned in a shared
    // column, the block centred.
    let mut sw_col = label_w(ui, &tr("docker.outline"))
        .max(label_w(ui, &tr("docker.fill")))
        + 6.0;
    if fountain {
        sw_col = sw_col.max(label_w(ui, &tr("contour.last_fill_color")) + 6.0);
    }
    corel_row(ui, &tr("docker.outline"), sw_col, 60.0, |ui| {
        changed |= color_pick_w(
            ui,
            &palette,
            "contour_outline_to",
            &mut s.outline_to,
            &tr("docker.outline_color"),
            true,
            60.0,
        );
    });
    corel_row(ui, &tr("docker.fill"), sw_col, 60.0, |ui| {
        changed |= color_pick_w(
            ui,
            &palette,
            "contour_fill_to",
            &mut s.fill_to,
            &tr("docker.fill_color"),
            true,
            60.0,
        );
    });
    if fountain {
        corel_row(ui, &tr("contour.last_fill_color"), sw_col, 60.0, |ui| {
            changed |= color_pick_w(
                ui,
                &palette,
                "contour_fill_end_to",
                &mut s.fill_end_to,
                &tr("contour.last_fill_color"),
                true,
                60.0,
            );
        });
    }

    corel_section(ui, &tr("docker.acceleration"));
    // Corel's sliders run the full width of the panel, each under its
    // own label.
    ui.label(tr("docker.object"));
    let mut obj = (s.accel_objects * 100.0).round() as i32;
    let obj_changed = ui
        .add(crate::ui::Slider::new(&mut obj, -100..=100).suffix(" %"))
        .rich_tip(crate::ui::tips::keyed("docker.object_acceleration"))
        .changed();
    if obj_changed {
        s.accel_objects = obj as f64 / 100.0;
        changed = true;
    }
    ui.label(tr("docker.color"));
    let mut col = (s.accel_colors * 100.0).round() as i32;
    let col_changed = ui
        .add(crate::ui::Slider::new(&mut col, -100..=100).suffix(" %"))
        .rich_tip(crate::ui::tips::keyed("docker.color_acceleration"))
        .changed();
    if col_changed {
        s.accel_colors = col as f64 / 100.0;
        changed = true;
    }
    // Linked, the two accelerations stay equal while one is dragged.
    if s.link_accel && (obj_changed || col_changed) {
        if obj_changed {
            s.accel_colors = s.accel_objects;
        } else {
            s.accel_objects = s.accel_colors;
        }
    }
    ui.checkbox(&mut s.link_accel, tr("docker.blend_link_accel"))
        .rich_tip(crate::ui::tips::keyed("docker.blend_link_accel"));

    let bare = has_bare(app);
    // Corel's Apply: full width, plain centred label.
    ui.add_space(6.0);
    let w = docker_form::fit_w(ui, f32::INFINITY);
    if ui
        .add_sized(
            egui::vec2(w, 26.0),
            egui::Button::new(tr("docker.apply")),
        )
        .on_hover_text(crate::ui::tips::pair("docker.apply", "contour.apply_desc"))
        .clicked()
        && bare
    {
        app.add_contour();
    }
    if app.selection.is_empty() {
        docker_form::indented(ui, |ui| {
            crate::ui::propbar::bar_hint(ui, tr("toolbar.contour_hint"));
        });
    }

    if changed {
        app.contour = s;
        app.apply_contour_settings();
    }
    let entered = focus_before.is_some()
        && ui.memory(|m| m.focused()).is_none()
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if entered {
        apply_on_enter(app);
    }
    docker_form::end_page(ui);
}

/// The controls, a group to a row.
pub fn contour_controls(app: &mut App, ui: &mut Ui) {
    contour_controls_in(app, ui, false);
}

/// A row of the controls: in the docker (`wrap`) it breaks onto further
/// lines when the panel is narrowed, as the Properties docker's rows do,
/// instead of running past the panel's edge (#4148); in the bar it stays
/// one line.
fn group_row<R>(ui: &mut Ui, wrap: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    if wrap {
        ui.horizontal_wrapped(add).inner
    } else {
        ui.horizontal(add).inner
    }
}

/// [`contour_controls`], its rows wrapped when `wrap` (the docker).
pub fn contour_controls_in(app: &mut App, ui: &mut Ui, wrap: bool) {
    app.sync_contour_settings();
    // A box of these controls typed into and left with Enter: the focus
    // it held before them is gone after them.
    let focus_before = ui.memory(|m| m.focused());
    let palette = app.palette.clone();
    let mut s = app.contour;
    let mut changed = false;
    group_row(ui, wrap, |ui| {
        for d in ContourDirection::ALL {
            if ui
                .iselectable(s.direction == d, d.key())
                .rich_tip(crate::ui::tips::keyed(d.key()))
                .clicked()
                && s.direction != d
            {
                s.direction = d;
                changed = true;
            }
        }
    });
    group_row(ui, wrap, |ui| {
        crate::ui::toolbar::dim_labelled_as(ui, "docker.steps", "contour.steps_desc", |ui| {
            // A slider (with its number box), stepped on a logarithmic
            // scale so the first steps are easy to pick (#1265).
            ui.add_enabled_ui(s.direction != ContourDirection::ToCenter, |ui| {
                changed |= ui
                    .add(
                        crate::ui::Slider::new(&mut s.steps, 1..=999)
                            .logarithmic(true)
                            .width(120.0),
                    )
                    .changed();
            });
        });
        // In the panel each control goes on a line of its own: wrapped
        // side by side they broke anywhere in a narrow panel and left the
        // height of a wide one unused (#4489).
        if wrap {
            ui.end_row();
        }
        let mut o = app.units.world_from_mm(s.offset);
        if crate::ui::toolbar::dim_labelled_as(ui, "docker.offset", "contour.offset_desc", |ui| {
            ui.add(
                NumField::new(&mut o)
                    .range(0.0..=app.units.world_from_mm(1000.0))
                    .length_decimals(app.settings.precision.min(10) as usize)
                    .unit_mm(app.units.world_to_mm(1.0))
                    .length_step(app.units.world_to_mm(1.0))
                    .suffix(format!(" {}", app.units.short()))
                    .width(76.0),
            )
        })
        .changed()
        {
            s.offset = app.units.world_to_mm(o);
            changed = true;
        }
        if wrap {
            ui.end_row();
        }
        crate::ui::keynav::ComboBox::from_id_salt("contour_corners")
            .selected_text(tr(join_key(s.corners)))
            .width(80.0)
            .show_ui(ui, |ui| {
                for j in [Join::Miter, Join::Round, Join::Bevel] {
                    if ui
                        .selectable_label(s.corners == j, tr(join_key(j)))
                        .clicked()
                        && s.corners != j
                    {
                        s.corners = j;
                        changed = true;
                    }
                }
            })
            .response
            .rich_tip(tr("contour.corners"));
    });
    // The last step's fill and outline colours, then the accelerations,
    // then the colour progression: the Corel docker's order (swatches,
    // acceleration, Linear/CW/CCW).
    group_row(ui, wrap, |ui| {
        changed |= color_pick(
            ui,
            &palette,
            "contour_fill_to",
            &mut s.fill_to,
            &tr("docker.fill_color"),
            true,
        );
        if wrap {
            ui.end_row();
        }
        changed |= color_pick(
            ui,
            &palette,
            "contour_outline_to",
            &mut s.outline_to,
            &tr("docker.outline_color"),
            true,
        );
        if wrap {
            ui.end_row();
        }
        // The end of a fountain fill (#1265): only fountain-filled
        // objects use it, their steps keeping the fountain.
        changed |= color_pick(
            ui,
            &palette,
            "contour_fill_end_to",
            &mut s.fill_end_to,
            &format!(
                "{}\n{}",
                tr("contour.last_fill_color"),
                tr("contour.last_fill_color_desc")
            ),
            true,
        );
    });
    group_row(ui, wrap, |ui| {
        changed |= accel(ui, "docker.object_acceleration", &mut s.accel_objects);
        if wrap {
            ui.end_row();
        }
        changed |= accel(ui, "docker.color_acceleration", &mut s.accel_colors);
    });
    group_row(ui, wrap, |ui| {
        crate::ui::keynav::ComboBox::from_id_salt("contour_blend")
            .selected_text(tr(blend_key(s.color_blend)))
            .width(110.0)
            .show_ui(ui, |ui| {
                for b in 0..3u8 {
                    if ui
                        .selectable_label(s.color_blend == b, tr(blend_key(b)))
                        .clicked()
                        && s.color_blend != b
                    {
                        s.color_blend = b;
                        changed = true;
                    }
                }
            })
            .response
            .rich_tip(tr("docker.color_blend"));
    });
    if changed {
        app.contour = s;
        app.apply_contour_settings();
    }
    let entered = focus_before.is_some()
        && ui.memory(|m| m.focused()).is_none()
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if entered {
        apply_on_enter(app);
    }
}

/// Enter in a box of the controls applies them as the Apply button does:
/// objects with no contour get one (d#2945; a contour already there
/// follows every change).
fn apply_on_enter(app: &mut App) {
    if app.selected_contour().is_none() && has_bare(app) {
        app.add_contour();
    }
}

/// Selected objects that can take a contour and have none: a group too,
/// drawn round its objects (#3245); Apply was not offered for one, so a
/// selected group seemed unable to take a contour (#3667). A picture too,
/// round its opaque pixels, as a drag with the tool gives it: Apply was
/// left off the bar and the panel for pictures (#5098).
fn has_bare(app: &App) -> bool {
    app.selected_shapes().iter().any(|s| {
        !s.effects
            .iter()
            .any(|e| matches!(e, tracedraw_core::live::Effect::Contour { .. }))
    })
}

/// Copy Contour From: the next object clicked gives the selected objects
/// its contour, as Object > Copy Effect > Contour From does (#3667).
fn start_copy_contour(app: &mut App) {
    app.pending_copy_effect = Some(crate::copy_effect::CopyKind::Contour);
    app.status = tr("status.click_source_object");
}

/// Apply (for selected objects with no contour), Clear Contour, Break
/// Apart and Copy Contour From.
pub fn contour_actions(app: &mut App, ui: &mut Ui) {
    contour_actions_in(app, ui, false);
}

/// [`contour_actions`], the buttons wrapped when `wrap` (the docker).
pub fn contour_actions_in(app: &mut App, ui: &mut Ui, wrap: bool) {
    let has = app.selected_contour().is_some();
    let bare = has_bare(app);
    group_row(ui, wrap, |ui| {
        if bare
            && ui
                .ibutton("docker.apply")
                .rich_tip(crate::ui::tips::pair("docker.apply", "contour.apply_desc"))
                .clicked()
        {
            app.add_contour();
        }
        if ui
            .add_enabled(has, crate::ui::btn_icons::Ib::new("contour.clear"))
            .rich_tip(crate::ui::tips::keyed("contour.clear"))
            .clicked()
        {
            app.clear_contour();
        }
        if ui
            .add_enabled(has, crate::ui::btn_icons::Ib::new("docker.break_apart"))
            .rich_tip(crate::ui::tips::pair(
                "docker.break_apart",
                "toolbar.effect_break_apart_desc",
            ))
            .clicked()
        {
            app.break_effect_groups();
        }
        // The object inside its outermost contour step, the step a frame
        // of its own (#5147).
        if ui
            .add_enabled(has, crate::ui::btn_icons::Ib::new("contour.clip_into"))
            .rich_tip(crate::ui::tips::pair(
                "contour.clip_into",
                "contour.clip_into_desc",
            ))
            .clicked()
        {
            app.clip_into_contour();
        }
        if ui
            .add_enabled(
                !app.selection.is_empty(),
                crate::ui::btn_icons::Ib::new("contour.copy_from"),
            )
            .rich_tip(crate::ui::tips::pair(
                "contour.copy_from",
                "contour.copy_from_desc",
            ))
            .clicked()
        {
            start_copy_contour(app);
        }
    });
}

/// The bar.
pub fn contour_bar(app: &mut App, ui: &mut Ui) {
    contour_controls(app, ui);
    sep(ui);
    contour_actions(app, ui);
    if app.selection.is_empty() {
        sep(ui);
        crate::ui::propbar::bar_hint(ui, tr("toolbar.contour_hint"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracedraw_core::{geometry::Rect, ShapeKind};

    #[test]
    fn the_bar_and_the_panel_draw() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.tool = crate::tools::Tool::Contour;
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square");
        let frame = |app: &mut App, panel: bool| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 400.0),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                if panel {
                    ui.vertical(|ui| {
                        contour_controls(app, ui);
                        contour_actions(app, ui);
                    });
                } else {
                    ui.horizontal(|ui| contour_bar(app, ui));
                }
            });
            out.textures_delta.clear();
        };
        for d in ContourDirection::ALL {
            app.contour.direction = d;
            frame(&mut app, false);
        }
        app.select(vec![id]);
        app.contour.direction = ContourDirection::Inside;
        app.add_contour();
        app.contour.direction = ContourDirection::Outside;
        frame(&mut app, true);
        assert_eq!(app.contour.direction, ContourDirection::Inside);
    }

    /// #4836: an object with a contour selected with the Pick tool shows
    /// the contour's controls on the property bar, read from its contour.
    #[test]
    fn the_pick_bar_shows_a_selected_objects_contour() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square");
        app.select(vec![id]);
        app.contour.steps = 4;
        app.add_contour();
        app.tool = crate::tools::Tool::Pick;
        app.contour.steps = 1;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            crate::ui::toolbar::property_bar(&mut app, ui);
        });
        out.textures_delta.clear();
        assert_eq!(app.contour.steps, 4, "the bar reads the object's contour");
    }

    /// #5098: a selected picture is offered Apply, and Apply gives it
    /// its contour.
    #[test]
    fn a_picture_is_offered_apply() {
        let mut app = App::headless();
        app.tool = crate::tools::Tool::Contour;
        let img = image::RgbaImage::from_fn(20, 20, |_, _| image::Rgba([200, 40, 40, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("png");
        let id = app
            .new_shape(ShapeKind::Bitmap {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                width_px: 20,
                height_px: 20,
                png: png.into(),
                fx: None,
            })
            .expect("picture");
        app.select(vec![id]);
        assert!(has_bare(&app), "Apply is offered for a picture");
        apply_on_enter(&mut app);
        let s = app.doc().find_shape(id).expect("picture");
        assert!(s
            .effects
            .iter()
            .any(|e| matches!(e, tracedraw_core::live::Effect::Contour { .. })));
        assert!(!has_bare(&app));
    }

    /// A selected group is offered Apply, and Copy Contour From gives
    /// the selection the contour of the object clicked next (#3667).
    #[test]
    fn a_group_is_offered_apply_and_a_contour_can_be_copied() {
        let mut app = App::headless();
        app.tool = crate::tools::Tool::Contour;
        let square = |app: &mut App, x: f64| {
            app.new_shape(ShapeKind::Rect {
                rect: Rect::new(x, 0.0, x + 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square")
        };
        let (a, b) = (square(&mut app, 0.0), square(&mut app, 30.0));
        app.select(vec![a, b]);
        app.group_selection();
        let g = app.selection[0];
        assert!(has_bare(&app), "a group without a contour is offered Apply");
        // The source: a third object with a contour of 4 steps.
        let src = square(&mut app, 100.0);
        app.select(vec![src]);
        app.contour.steps = 4;
        app.add_contour();
        let contour = |app: &App, id| {
            app.doc().find_shape(id).and_then(|s| {
                s.effects
                    .iter()
                    .find(|e| matches!(e, tracedraw_core::live::Effect::Contour { .. }))
                    .cloned()
            })
        };
        let want = contour(&app, src).expect("the source has a contour");
        app.select(vec![g]);
        start_copy_contour(&mut app);
        assert_eq!(
            app.pending_copy_effect,
            Some(crate::copy_effect::CopyKind::Contour)
        );
        let kind = app.pending_copy_effect.take().expect("waiting");
        app.copy_effect_from(src, kind);
        assert_eq!(contour(&app, g), Some(want));
    }

    #[test]
    fn enter_in_a_box_of_the_panel_applies_the_contour() {
        let ctx = crate::theme::ui_context();
        let mut app = App::headless();
        app.tool = crate::tools::Tool::Contour;
        let id = app
            .new_shape(ShapeKind::Rect {
                rect: Rect::new(0.0, 0.0, 20.0, 20.0),
                radius: 0.0,
                corners: None,
            })
            .expect("square");
        app.select(vec![id]);
        let key = |key: egui::Key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        let frame = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 800.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                ui.vertical(|ui| {
                    contour_controls(app, ui);
                    contour_actions(app, ui);
                });
            });
            out.textures_delta.clear();
        };
        frame(&mut app, Vec::new());
        // Tab to the first number box (a text field) of the panel.
        let mut in_box = false;
        for _ in 0..40 {
            frame(&mut app, vec![key(egui::Key::Tab)]);
            frame(&mut app, Vec::new());
            let focused = ctx.memory(|m| m.focused());
            if focused.is_some_and(|f| egui::TextEdit::load_state(&ctx, f).is_some()) {
                in_box = true;
                break;
            }
        }
        assert!(in_box, "a number box takes the focus");
        assert!(app.selected_contour().is_none());
        frame(&mut app, vec![key(egui::Key::Enter)]);
        assert!(
            app.selected_contour().is_some(),
            "Enter applied the contour as Apply does"
        );
        // Enter again does not stack a second contour.
        let effects = |app: &App| app.selected_shapes()[0].effects.len();
        let n = effects(&app);
        apply_on_enter(&mut app);
        assert_eq!(effects(&app), n);
    }
}
