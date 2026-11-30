---
egui_stack: patch
---

A tab or a group dropped into a float of a `DockSpace` that already exists joins it again, as before 0.31.1: joining a window is no longer judged by the rule against tearing off a new one, so neither the source dock's `DockRules::windows` nor `TabViewer::allowed_in_windows` refuses it. The float's own `DockRules::accept_drops` (now also checked again when a drop from another viewport lands) and the viewer's veto (`TabViewer::dock_drop_allowed`, or the bus's `stack.dock.drop`) still decide; tearing off a new float still follows the source's rules.
