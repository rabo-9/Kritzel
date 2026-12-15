//! Adapt the legacy winit UIKit window geometry to egui's content area.
use eframe::egui;

/// eframe's root Ui spans the viewport even when safe-area insets are supplied.
/// Give the shared app a Ui whose layout and clipping use the safe content area.
pub(super) fn content_ui(parent: &mut egui::Ui) -> egui::Ui {
    let rect = parent.max_rect().intersect(parent.ctx().content_rect());
    let mut ui = parent.new_child(
        egui::UiBuilder::new()
            .id_salt("ipad_content")
            .max_rect(rect)
            .layout(*parent.layout()),
    );
    ui.shrink_clip_rect(rect);
    ui
}

#[cfg(target_os = "ios")]
pub(super) fn update_safe_area(raw: &mut egui::RawInput, zoom: f32) {
    if let Some(insets) = winit::platform::ios::safe_area_insets() {
        apply_safe_area(raw, insets, zoom);
    }
}

fn apply_safe_area(raw: &mut egui::RawInput, insets: [f32; 4], zoom: f32) {
    if !zoom.is_finite() || zoom <= 0.0 || insets.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return;
    }
    let [left, right, top, bottom] = insets.map(|v| v / zoom);
    // Query UIKit each time so rotation, fullscreen and window changes can
    // decrease as well as increase the reserved space.
    raw.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
        left,
        right,
        top,
        bottom,
    }));
}

/// The iOS winit adapter reserves bit 63 for UITouchType::Pencil.
/// Finger pressure is deliberately irrelevant to this classification.
pub(super) fn pencil_ids(raw: &egui::RawInput) -> impl Iterator<Item = u64> + '_ {
    raw.events.iter().filter_map(|event| match event {
        egui::Event::Touch { id, .. } if id.0 & (1u64 << 63) != 0 => Some(id.0),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, Rect, pos2, vec2};

    #[test]
    fn pencil_identity_survives_zero_pressure_release_and_finger_force() {
        let pen_id = (1u64 << 63) | 42;
        let mut raw = RawInput::default();
        for phase in [
            egui::TouchPhase::Start,
            egui::TouchPhase::Move,
            egui::TouchPhase::End,
            egui::TouchPhase::Cancel,
        ] {
            raw.events = vec![
                egui::Event::Touch {
                    device_id: egui::TouchDeviceId(0),
                    id: egui::TouchId(pen_id),
                    phase,
                    pos: pos2(20.0, 30.0),
                    force: None,
                },
                egui::Event::Touch {
                    device_id: egui::TouchDeviceId(0),
                    id: egui::TouchId(43),
                    phase,
                    pos: pos2(40.0, 30.0),
                    force: Some(0.8),
                },
            ];
            assert_eq!(pencil_ids(&raw).collect::<Vec<_>>(), vec![pen_id]);
        }
    }

    #[test]
    fn taps_hit_the_visible_button_in_fullscreen_and_windowed_mode() {
        for (size, zoom) in [
            (vec2(1194.0, 834.0), 1.0),
            (vec2(834.0, 1194.0), 1.0),
            (vec2(600.0, 800.0), 1.0),
            (vec2(1194.0, 834.0), 1.5),
        ] {
            let ctx = Context::default();
            let screen = Rect::from_min_size(pos2(0.0, 0.0), size / zoom);
            let mut button = Rect::NOTHING;
            for step in 0..3 {
                let mut raw = RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                apply_safe_area(&mut raw, [0.0, 0.0, 24.0, 20.0], zoom);
                if step > 0 {
                    raw.events.push(egui::Event::PointerMoved(button.center()));
                    raw.events.push(egui::Event::PointerButton {
                        pos: button.center(),
                        button: egui::PointerButton::Primary,
                        pressed: step == 1,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let output = ctx.run_ui(raw, |root| {
                    let content = content_ui(root);
                    button = Rect::from_min_size(
                        content.max_rect().right_bottom() - vec2(140.0, 80.0),
                        vec2(124.0, 56.0),
                    );
                    let response =
                        content.interact(button, egui::Id::unique("new"), egui::Sense::click());
                    if step == 2 {
                        assert!(response.clicked());
                    }
                });
                output.drop_without_applying_deltas();
            }
        }
    }

    #[test]
    fn app_layout_avoids_system_bars_after_rotation_and_resize() {
        let ctx = Context::default();
        for (width, height, origin) in [
            (1194.0, 834.0, pos2(0.0, 0.0)),
            (834.0, 1194.0, pos2(0.0, 0.0)),
            (600.0, 800.0, pos2(120.0, 40.0)),
        ] {
            let outer = Rect::from_min_size(origin, vec2(width, height));
            let inner =
                Rect::from_min_max(outer.min + vec2(0.0, 24.0), outer.max - vec2(0.0, 20.0));
            let screen = Rect::from_min_size(pos2(0.0, 0.0), outer.size());
            let mut raw = RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let viewport = raw.viewports.get_mut(&raw.viewport_id).unwrap();
            viewport.inner_rect = Some(inner);
            viewport.outer_rect = Some(outer);
            apply_safe_area(&mut raw, [0.0, 0.0, 24.0, 20.0], 1.0);
            let output = ctx.run_ui(raw, |root| {
                // Regression: setting safe_area_insets alone leaves this root full size.
                assert_eq!(root.max_rect(), screen);
                let content = content_ui(root);
                let expected = Rect::from_min_max(pos2(0.0, 24.0), pos2(width, height - 20.0));
                assert_eq!(content.max_rect(), expected);
                assert_eq!(content.clip_rect(), expected);
                let button = Rect::from_min_size(
                    content.max_rect().right_bottom() - vec2(140.0, 80.0),
                    vec2(124.0, 56.0),
                );
                assert!(expected.contains_rect(button));
                assert_eq!(
                    content
                        .interact(button, egui::Id::unique("new"), egui::Sense::click())
                        .rect,
                    button
                );
            });
            output.drop_without_applying_deltas();
        }
    }
}
