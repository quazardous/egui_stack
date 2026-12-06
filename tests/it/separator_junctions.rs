//! Where perpendicular separators meet, dragging the junction moves them together: a grid's
//! crossing moves its column and its row line, and a T (a separator ending on another one)
//! moves both. Each separator still moves alone away from the junction, and
//! `SeparatorStyle::junctions` turns junctions off.

use egui::{Id, Pos2, Rect, Ui, Vec2, WidgetText, pos2, vec2};
use egui_kittest::Harness;
use egui_stack::{DockArea, DockState, GridLayout, NodeIndex, Style, TabViewer};

struct Viewer;

impl TabViewer for Viewer {
    type Tab = String;

    fn id(&mut self, tab: &mut String) -> Id {
        Id::unique(tab.as_str())
    }

    fn title(&mut self, tab: &mut String) -> WidgetText {
        tab.as_str().into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut String) {
        ui.label(format!("Body of {tab}"));
    }
}

struct App {
    dock_state: DockState<String>,
    junctions: bool,
}

fn harness(dock_state: DockState<String>, junctions: bool) -> Harness<'static, App> {
    let mut harness = Harness::builder().with_size([800.0, 600.0]).build_ui_state(
        |ui, app: &mut App| {
            let mut style = Style::from_egui(ui.style());
            style.separator.junctions = app.junctions;
            DockArea::new(&mut app.dock_state)
                .style(style)
                .show_inside(ui, &mut Viewer);
        },
        App {
            dock_state,
            junctions,
        },
    );
    harness.run();
    harness
}

/// A grid of four views, two by two.
fn grid(junctions: bool) -> Harness<'static, App> {
    let mut dock_state = DockState::new(vec!["A".to_owned()]);
    let tree = dock_state.main_surface_mut();
    let mut last = NodeIndex::root();
    for name in ["B", "C", "D"] {
        last = tree.split_right(last, 0.5, vec![name.to_owned()])[1];
    }
    assert!(tree.arrange_as_grid(NodeIndex::root(), GridLayout::Auto));
    harness(dock_state, junctions)
}

/// `A` on the left above `C`, `B` on the right: the separator between `A` and `C` ends on the
/// one between the left column and `B`, a T.
fn tee() -> Harness<'static, App> {
    let mut dock_state = DockState::new(vec!["A".to_owned()]);
    let tree = dock_state.main_surface_mut();
    let [left, _] = tree.split_right(NodeIndex::root(), 0.5, vec!["B".to_owned()]);
    tree.split_below(left, 0.5, vec!["C".to_owned()]);
    harness(dock_state, true)
}

/// The rect of the leaf showing `tab`.
fn leaf(harness: &Harness<'_, App>, tab: &str) -> Rect {
    let tree = harness.state().dock_state.main_surface();
    let (node, _) = tree.find_tab(&tab.to_owned()).expect("docked");
    tree[node].rect().unwrap()
}

/// Drags from `start` by `by`, in small steps as a hand would.
fn drag(harness: &mut Harness<'_, App>, start: Pos2, by: Vec2) {
    harness.hover_at(start);
    harness.step();
    harness.drag_at(start);
    harness.step();
    for step in 1..=5 {
        harness.hover_at(start + by * (step as f32 / 5.0));
        harness.step();
    }
    harness.drop_at(start + by);
    harness.run();
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 2.0
}

#[test]
#[cfg_attr(miri, ignore = "drives a whole UI; too slow under Miri")]
fn a_grids_crossing_moves_its_column_and_its_row_line() {
    let mut harness = grid(true);
    let a = leaf(&harness, "A");
    let crossing = a.right_bottom() + vec2(0.5, 0.5);
    drag(&mut harness, crossing, vec2(60.0, 40.0));

    let moved = leaf(&harness, "A");
    assert!(near(moved.width(), a.width() + 60.0), "{a:?} {moved:?}");
    assert!(near(moved.height(), a.height() + 40.0), "{a:?} {moved:?}");
    // The other cells follow the lines.
    assert!(near(leaf(&harness, "D").left(), moved.right()));
    assert!(near(leaf(&harness, "D").top(), moved.bottom()));
}

#[test]
#[cfg_attr(miri, ignore = "drives a whole UI; too slow under Miri")]
fn a_tee_moves_both_separators() {
    let mut harness = tee();
    let a = leaf(&harness, "A");
    let tee = a.right_bottom() + vec2(0.5, 0.5);
    drag(&mut harness, tee, vec2(-50.0, 30.0));

    let moved = leaf(&harness, "A");
    assert!(near(moved.width(), a.width() - 50.0), "{a:?} {moved:?}");
    assert!(near(moved.height(), a.height() + 30.0), "{a:?} {moved:?}");
    assert!(near(leaf(&harness, "B").left(), moved.right()));
}

#[test]
#[cfg_attr(miri, ignore = "drives a whole UI; too slow under Miri")]
fn away_from_the_junction_a_separator_moves_alone() {
    let mut harness = grid(true);
    let a = leaf(&harness, "A");
    // On the column line, halfway up `A`.
    let on_column_line = pos2(a.right() + 0.5, a.center().y);
    drag(&mut harness, on_column_line, vec2(60.0, 40.0));

    let moved = leaf(&harness, "A");
    assert!(near(moved.width(), a.width() + 60.0), "{a:?} {moved:?}");
    assert_eq!(moved.height(), a.height(), "the row line stays");
}

#[test]
#[cfg_attr(miri, ignore = "drives a whole UI; too slow under Miri")]
fn without_junctions_a_crossing_moves_one_line() {
    let mut harness = grid(false);
    let a = leaf(&harness, "A");
    let crossing = a.right_bottom() + vec2(0.5, 0.5);
    drag(&mut harness, crossing, vec2(60.0, 40.0));

    let moved = leaf(&harness, "A");
    let width = !near(moved.width(), a.width());
    let height = !near(moved.height(), a.height());
    assert!(width != height, "one line moves: {a:?} {moved:?}");
}

#[test]
#[cfg_attr(miri, ignore = "drives a whole UI; too slow under Miri")]
fn a_double_click_on_a_junction_evens_its_separators() {
    let mut harness = grid(true);
    let a = leaf(&harness, "A");
    drag(
        &mut harness,
        a.right_bottom() + vec2(0.5, 0.5),
        vec2(60.0, 40.0),
    );
    let a = leaf(&harness, "A");
    let crossing = a.right_bottom() + vec2(0.5, 0.5);
    // Once the drag's release is too old to count (egui counts clicks over 0.6 s).
    for _ in 0..40 {
        harness.step();
    }
    harness.hover_at(crossing);
    harness.run();
    for pressed in [true, false, true, false] {
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: crossing,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.step();
    harness.run();

    let even = leaf(&harness, "A");
    let d = leaf(&harness, "D");
    assert!(near(even.width(), d.width()), "{even:?} {d:?}");
    assert!(near(even.height(), d.height()), "{even:?} {d:?}");
}
