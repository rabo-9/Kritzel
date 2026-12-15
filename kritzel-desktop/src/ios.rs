//! Adapt the legacy winit UIKit window geometry to egui's content area.
use eframe::egui;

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
