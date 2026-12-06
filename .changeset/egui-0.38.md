---
egui_stack: major
---

egui_stack requires egui 0.38. The fading of a window being dragged over a dock now also fades the colours egui 0.38 adds to `Visuals` (inline code, striped grids, tables). Migration: bump `egui` (and `eframe`, `egui_kittest`) to 0.38 together with egui_stack; nothing changes in code using egui_stack's own API.
