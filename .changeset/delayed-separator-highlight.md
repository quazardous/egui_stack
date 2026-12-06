---
egui_stack: minor
---

Separators, the sashes of a layout and the boundaries of a section stack light up like the resize lines of egui 0.38's panels and windows: passing the pointer over one no longer flashes it; the hover colour fades in once the pointer rests on it, following egui's `Style::hover_highlight` and `Style::animation_time`, and shows at once while it is pressed, dragged or focused. `SeparatorPaint`, `SashPaint` and `SectionBoundaryPaint` have a new field, `highlight`, from `0.0` to `1.0`, for a custom painter to fade in the same way.
