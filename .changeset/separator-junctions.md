---
egui_stack: major
---

Where perpendicular separators meet, dragging the junction moves them all at once: a grid's crossing moves its column and its row line, and where a separator ends on another one (a T) both move, each along its own axis and within its own bounds; a double click on a junction evens them all. Separators that almost line up, closer than `SeparatorStyle::junction_merge_distance` (8 points by default), share one junction. `SeparatorStyle::junctions` (`true` by default) turns it off. Junctions are a pointer gesture: they take no keyboard focus, and the keyboard still moves each separator on its own. Ported from egui_dock's junction dragging (egui_dock pull request #338), for egui_stack's linear nodes of any number of children and its grids. Migration: a `SeparatorStyle` written as a struct literal adds `junctions` and `junction_merge_distance`, or ends with `..Default::default()`.
