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

pub(super) fn update_safe_area(raw: &mut egui::RawInput) {
    let Some(viewport) = raw.viewports.get(&raw.viewport_id) else {
        return;
    };
    let (Some(inner), Some(outer)) = (viewport.inner_rect, viewport.outer_rect) else {
        return;
    };
    if !inner.is_finite() || !outer.is_finite() || !outer.is_positive() {
        return;
    }
    let safe = inner.intersect(outer);
    if !safe.is_positive() {
        return;
    }

    // winit 0.30's inner rectangle excludes UIKit's status and home-indicator
    // areas. egui-winit uses the outer rectangle for rendering, but its scene-
    // based inset query misses our legacy window. All geometry here is already
    // in egui points, including the current zoom factor.
    let existing = raw.safe_area_insets.unwrap_or_default().0;
    raw.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
        left: existing.left.max(safe.left() - outer.left()),
        right: existing.right.max(outer.right() - safe.right()),
        top: existing.top.max(safe.top() - outer.top()),
        bottom: existing.bottom.max(outer.bottom() - safe.bottom()),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, Rect, pos2, vec2};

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
            update_safe_area(&mut raw);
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
