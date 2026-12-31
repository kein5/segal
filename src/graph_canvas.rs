//! The ground of a node graph: a view that pans and zooms, its grid and its wires.
//!
//! [`GraphCanvas`] draws the grid and the wires, places the cards over them and moves the view.
//! The application keeps the graph. It says where each wire starts and ends, declares the cards
//! at their own positions and decides what a click or a drag on a card does.
//!
//! Positions are in graph coordinates. A point is shown at `origin + pan + zoom * point`, where
//! `origin` is the top left of the canvas in the window. [`GraphView`] converts both ways.
//!
//! | Gesture | What it does |
//! | --- | --- |
//! | Drag the ground, or drag anywhere with the middle button | Pans |
//! | Mouse wheel, pinch, or Ctrl (Command) with a scroll | Zooms around the pointer |
//! | Two-finger scroll | Pans |
//! | Arrow keys on the ground | Pan by [`GRAPH_PAN_STEP`] |
//! | Page Up and Page Down on the ground | Zoom around the middle |
//! | Home on the ground | Fits the content |

use std::fmt::Display;

use std::time::Duration;

use cpui::accesskit::Role;
use cpui::{Color, Key, LineCap, Painter, Path, Rect, Response, Sizing, StrokeStyle, Ui};

use crate::SegalTheme;

/// The range the graph can be edited in. Below it labels and targets are too small to use.
pub const GRAPH_ZOOM_MIN: f32 = 0.25;
pub const GRAPH_ZOOM_MAX: f32 = 4.0;
/// One press of a zoom button or key multiplies or divides the zoom by this.
pub const GRAPH_ZOOM_STEP: f32 = 1.25;
/// One press of an arrow key moves the view this far, in window px.
pub const GRAPH_PAN_STEP: f32 = 32.0;
/// Space [`GraphView::fit`] leaves around the content, in window px.
pub const GRAPH_FIT_PADDING: f32 = 24.0;
/// How far from a wire a press still takes it, in window px.
pub const WIRE_HIT_DISTANCE: f32 = 12.0;

/// Distance between the grid's dots at 100%, in graph px.
const GRID_STEP: f32 = 24.0;
/// The dots never stand closer than this in the window. The grid drops every other row instead.
const GRID_MIN_GAP: f32 = 16.0;
/// The level part of an angled wire at each end, in window px.
const STUB: f32 = 16.0;
/// Longer than CPUI's own limit between two clicks, which also has to hold.
const DOUBLE_CLICK: Duration = Duration::from_secs(1);
const WIRE_WIDTH: f32 = 2.0;
/// A press that moves less than this is a click, not a pan.
const DRAG_THRESHOLD: f32 = 4.0;
/// Wheel travel, in px, that doubles or halves the zoom.
const WHEEL_DOUBLING: f32 = 240.0;

/// Which part of the graph the canvas shows, and how large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphView {
    /// Where the graph's origin is, from the top left of the canvas in window px.
    pub pan: (f32, f32),
    /// Window px for each graph px.
    pub zoom: f32,
}

impl Default for GraphView {
    fn default() -> Self {
        Self { pan: (0.0, 0.0), zoom: 1.0 }
    }
}

impl GraphView {
    /// Where the graph point `at` is in the window. `origin` is the canvas's top left there.
    pub fn to_window(self, origin: (f32, f32), at: (f32, f32)) -> (f32, f32) {
        (origin.0 + self.pan.0 + self.zoom * at.0, origin.1 + self.pan.1 + self.zoom * at.1)
    }

    /// The graph point under the window point `at`.
    pub fn to_graph(self, origin: (f32, f32), at: (f32, f32)) -> (f32, f32) {
        ((at.0 - origin.0 - self.pan.0) / self.zoom, (at.1 - origin.1 - self.pan.1) / self.zoom)
    }

    /// Multiplies the zoom by `factor`, within [`GRAPH_ZOOM_MIN`] and [`GRAPH_ZOOM_MAX`]. The
    /// graph point under `at` stays where it is. `at` counts from the canvas's top left.
    #[must_use]
    pub fn zoomed(self, factor: f32, at: (f32, f32)) -> Self {
        let zoom = (self.zoom * factor).clamp(GRAPH_ZOOM_MIN, GRAPH_ZOOM_MAX);
        let (x, y) = self.to_graph((0.0, 0.0), at);
        Self { pan: (at.0 - zoom * x, at.1 - zoom * y), zoom }
    }

    /// Pans just enough to show `part`, a rectangle in graph px, on a canvas of `size`. Use it
    /// when the keyboard reaches a card outside the canvas. A part larger than the canvas shows
    /// its top left.
    #[must_use]
    pub fn revealed(self, part: Rect, size: (f32, f32)) -> Self {
        let along = |pan: f32, start: f32, length: f32, size: f32| {
            let (low, high) = (pan + self.zoom * start, pan + self.zoom * (start + length));
            let past = (high + GRAPH_FIT_PADDING - size).max(0.0);
            let short = (GRAPH_FIT_PADDING - (low - past)).max(0.0);
            if past > 0.0 || low < GRAPH_FIT_PADDING { pan - past + short } else { pan }
        };
        let pan = (along(self.pan.0, part.x, part.w, size.0), along(self.pan.1, part.y, part.h, size.1));
        Self { pan, ..self }
    }

    /// The view that shows all of `content`, a rectangle in graph px, in the middle of a canvas
    /// of `size`. It never enlarges the content past 100%. Content too large for
    /// [`GRAPH_ZOOM_MIN`] is centered at that zoom. Empty content gives the default view.
    pub fn fit(content: Rect, size: (f32, f32)) -> Self {
        if content.w <= 0.0 || content.h <= 0.0 || size.0 <= 0.0 || size.1 <= 0.0 {
            return Self::default();
        }
        let room = |length: f32| (length - 2.0 * GRAPH_FIT_PADDING).max(1.0);
        let zoom = (room(size.0) / content.w).min(room(size.1) / content.h).clamp(GRAPH_ZOOM_MIN, 1.0);
        let middle = |start: f32, length: f32, size: f32| size / 2.0 - zoom * (start + length / 2.0);
        Self { pan: (middle(content.x, content.w, size.0), middle(content.y, content.h, size.1)), zoom }
    }
}

/// The course a [`Wire`] takes between its ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WireShape {
    /// Straight between two short level ends.
    #[default]
    Angled,
    /// A smooth curve that leaves and arrives level.
    Curved,
}

/// What a [`Wire`] shows about itself besides its keyboard focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WireState {
    #[default]
    Normal,
    /// The pointer is on it.
    Hovered,
    /// Drawn as a double line, so the state is not told by color alone.
    Selected,
    /// Quieter than the others, for example while a compatible port is looked for.
    Faded,
    /// Dashed: not connected yet.
    Draft,
}

/// A connection, from an output port on the left to an input port on the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wire {
    from: (f32, f32),
    to: (f32, f32),
    color: Color,
    shape: WireShape,
    state: WireState,
    focused: bool,
}

impl Wire {
    /// A wire between two points in graph px. Take them from
    /// [`port_center_at`](crate::node_card::port_center_at) and the card's position.
    pub fn new(from: (f32, f32), to: (f32, f32), color: Color) -> Self {
        Self { from, to, color, shape: WireShape::default(), state: WireState::default(), focused: false }
    }

    #[must_use]
    pub fn shape(mut self, shape: WireShape) -> Self {
        self.shape = shape;
        self
    }

    #[must_use]
    pub fn state(mut self, state: WireState) -> Self {
        self.state = state;
        self
    }

    /// Draws the focus ring around the handle in the middle.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// The corners of the wire on the canvas, from its top left in window px. A curve is given
    /// as short straight pieces.
    fn points(&self, view: GraphView) -> Vec<(f32, f32)> {
        let (a, b) = (view.to_window((0.0, 0.0), self.from), view.to_window((0.0, 0.0), self.to));
        let dx = b.0 - a.0;
        match self.shape {
            WireShape::Angled => {
                // Short gaps keep both level ends, and a wire going back keeps them whole.
                let stub = if dx > 0.0 { stub(view).min(dx / 3.0) } else { stub(view) };
                vec![a, (a.0 + stub, a.1), (b.0 - stub, b.1), b]
            }
            WireShape::Curved => {
                let pull = curve_pull(a, b);
                let (c, d) = ((a.0 + pull, a.1), (b.0 - pull, b.1));
                (0..=CURVE_PIECES).map(|i| cubic([a, c, d, b], i as f32 / CURVE_PIECES as f32)).collect()
            }
        }
    }

    fn path(&self, points: &[(f32, f32)]) -> Path {
        let mut path = Path::new();
        let (a, b) = (points[0], points[points.len() - 1]);
        path.move_to(a.0, a.1);
        match self.shape {
            WireShape::Angled => {
                for &(x, y) in &points[1..] {
                    path.line_to(x, y);
                }
            }
            WireShape::Curved => {
                let pull = curve_pull(a, b);
                path.cubic_to(a.0 + pull, a.1, b.0 - pull, b.1, b.0, b.1);
            }
        }
        path
    }

    /// The part of the wire away from its ends. Wires that share a port run together there, and
    /// a rim around one would cut into the others.
    fn rim(&self, view: GraphView, points: &[(f32, f32)]) -> Option<Path> {
        let length: f32 = points.windows(2).map(|ends| segment_distance(ends[0], ends[1], ends[1])).sum();
        let (from, to) = (2.0 * stub(view), length - 2.0 * stub(view));
        if from >= to {
            return None;
        }
        let (mut path, mut passed, mut started) = (Path::new(), 0.0, false);
        for ends in points.windows(2) {
            let (a, b) = (ends[0], ends[1]);
            let step = segment_distance(a, b, b);
            let at = |distance: f32| {
                let t = if step > 0.0 { ((distance - passed) / step).clamp(0.0, 1.0) } else { 0.0 };
                (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
            };
            if passed + step >= from && passed <= to {
                if !started {
                    let (x, y) = at(from);
                    path.move_to(x, y);
                    started = true;
                }
                let (x, y) = at(to);
                path.line_to(x, y);
            }
            passed += step;
        }
        Some(path)
    }

    /// Drawn over the wires that say less.
    fn layer(&self) -> u8 {
        match self.state {
            WireState::Faded => 0,
            WireState::Normal | WireState::Draft => 1,
            WireState::Hovered => 2,
            WireState::Selected => 3,
        }
    }

    /// How far the wire passes from `at`, in window px. Both count from the canvas's top left.
    pub fn distance(&self, view: GraphView, at: (f32, f32)) -> f32 {
        let points = self.points(view);
        points.windows(2).map(|ends| segment_distance(at, ends[0], ends[1])).fold(f32::INFINITY, f32::min)
    }

    /// The point halfway along the wire, in graph px. A menu or a label for it goes here.
    pub fn middle(&self) -> (f32, f32) {
        ((self.from.0 + self.to.0) / 2.0, (self.from.1 + self.to.1) / 2.0)
    }
}

const CURVE_PIECES: usize = 24;

fn curve_pull(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    // A wire going back needs room to turn, but no more than its length calls for.
    if dx >= 0.0 { (dx / 2.0).max((dy.abs() / 2.0).min(STUB * 2.0)) } else { (-dx / 2.0 + STUB * 2.0).min(STUB * 8.0) }
}

/// The level end of a wire. It grows with the cards, or their ports would cover it.
fn stub(view: GraphView) -> f32 {
    STUB * view.zoom.max(1.0)
}

fn cubic([a, b, c, d]: [(f32, f32); 4], t: f32) -> (f32, f32) {
    let s = 1.0 - t;
    let (wa, wb, wc, wd) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
    (wa * a.0 + wb * b.0 + wc * c.0 + wd * d.0, wa * a.1 + wb * b.1 + wc * c.1 + wd * d.1)
}

fn segment_distance(at: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    // A segment of no length is a point.
    let t = if length > 0.0 { (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    (at.0 - a.0 - t * dx).hypot(at.1 - a.1 - t * dy)
}

/// The wire nearest to `at` within [`WIRE_HIT_DISTANCE`]. `at` counts from the canvas's top left.
/// Of two at the same distance the later one wins, since it is drawn on top.
pub fn wire_at(wires: &[Wire], view: GraphView, at: (f32, f32)) -> Option<usize> {
    let near = wires.iter().enumerate().map(|(i, wire)| (i, wire.distance(view, at)));
    near.filter(|&(_, d)| d <= WIRE_HIT_DISTANCE)
        .reduce(|best, next| if next.1 <= best.1 { next } else { best })
        .map(|w| w.0)
}

/// Paints the grid of dots over the whole canvas. The dots keep their size at every zoom and
/// follow the theme's UI scaling. They stand at least 16 px apart.
pub fn paint_graph_grid(p: &mut Painter<'_>, theme: &SegalTheme, view: GraphView) {
    let (w, h) = p.size();
    let mut gap = GRID_STEP * view.zoom.max(0.01);
    while gap < GRID_MIN_GAP {
        gap *= 2.0;
    }
    let (color, r) = (theme.control_palette().border, crate::widgets::scale(theme));
    let first = |pan: f32| pan.rem_euclid(gap);
    let mut y = first(view.pan.1);
    while y < h {
        let mut x = first(view.pan.0);
        while x < w {
            p.rounded(Rect::new(x - r, y - r, 2.0 * r, 2.0 * r), r, color);
            x += gap;
        }
        y += gap;
    }
}

/// Paints one wire. Its strokes keep their width at every zoom and follow the theme's UI
/// scaling. A rim of the canvas color keeps it apart from the wires it crosses.
pub fn paint_wire(p: &mut Painter<'_>, theme: &SegalTheme, view: GraphView, wire: &Wire) {
    let points = wire.points(view);
    let (w, h) = p.size();
    let f = crate::widgets::scale(theme);
    let reach = 12.0 * f;
    let outside = |low: fn(&(f32, f32)) -> f32, size: f32| {
        points.iter().all(|at| low(at) < -reach) || points.iter().all(|at| low(at) > size + reach)
    };
    if outside(|at| at.0, w) || outside(|at| at.1, h) {
        return;
    }
    let (path, ground) = (wire.path(&points), theme.palette.canvas);
    let color = if wire.state == WireState::Faded { wire.color.alpha(0.35) } else { wire.color };
    let width = match wire.state {
        WireState::Hovered => WIRE_WIDTH + 1.0,
        WireState::Selected => WIRE_WIDTH * 3.0,
        _ => WIRE_WIDTH,
    };
    let stroke = |width: f32| StrokeStyle::new(width * f).cap(LineCap::Round);
    if wire.state != WireState::Faded
        && let Some(rim) = wire.rim(view, &points)
    {
        p.stroke_path(&rim, StrokeStyle::new((width + 4.0) * f), ground);
    }
    if wire.state == WireState::Draft {
        p.stroke_path(&path, stroke(width).dash(&[6.0 * f, 6.0 * f], 0.0), color);
    } else {
        p.stroke_path(&path, stroke(width), color);
    }
    if wire.state == WireState::Selected {
        p.stroke_path(&path, stroke(WIRE_WIDTH), ground);
    }
    if wire.focused || matches!(wire.state, WireState::Hovered | WireState::Selected) {
        let (x, y) = view.to_window((0.0, 0.0), wire.middle());
        let mut disc = |r: f32, color: Color| {
            let r = r * f;
            p.rounded(Rect::new(x - r, y - r, 2.0 * r, 2.0 * r), r, color);
        };
        if wire.focused {
            disc(10.0, ground);
            disc(9.0, theme.palette.focus);
        }
        disc(7.0, ground);
        disc(5.0, color);
    }
}

/// What the pointer and the keyboard did on a [`GraphCanvas`] this frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct GraphCanvasResponse<R> {
    /// The ground under the cards. It has the keyboard after a press on it.
    pub ground: Response,
    /// Where the canvas is in the window.
    pub area: Rect,
    /// The graph point under the pointer, while the pointer is on the canvas or a card.
    pub pointer: Option<(f32, f32)>,
    /// The wire under the pointer, unless a card or a control is over it there.
    pub wire: Option<usize>,
    /// The ground was clicked and the view did not move. A click on a wire counts too.
    pub clicked: bool,
    /// The ground was clicked twice in a row. [`Response::double_clicked`] of `ground` also
    /// counts a first click on something else, such as a dialog that the click closed.
    pub double_clicked: bool,
    /// What the closure that declares the cards returned.
    pub content: R,
}

/// The ground of a graph, declared with [`GraphCanvas::show`].
///
/// ```
/// use segal_cpui::{cpui, GraphCanvas, GraphView, SegalTheme, Wire};
/// let theme = SegalTheme::default();
/// let mut view = GraphView::default();
/// cpui::doctest::show(move |ui| {
///     let wires = [Wire::new((120.0, 40.0), (200.0, 80.0), theme.palette.secondary_text)];
///     GraphCanvas::new("Photo pipeline").wires(&wires).show(ui, &theme, &mut view, |ui| {
///         ui.column().absolute().left(20).top(20).children(|ui| {
///             ui.text("A card goes here");
///         });
///     });
/// });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "a canvas is declared by `show`"]
pub struct GraphCanvas<'a> {
    label: &'a str,
    wires: &'a [Wire],
    content: Option<Rect>,
}

/// A pan under way: the pointer and the pan when it began, and whether it moved.
#[derive(Clone, Copy)]
struct Pan {
    from: (f32, f32),
    pan: (f32, f32),
    moved: bool,
    middle: bool,
}

impl<'a> GraphCanvas<'a> {
    /// `label` names the graph for assistive technology.
    pub fn new(label: &'a str) -> Self {
        Self { label, wires: &[], content: None }
    }

    /// The wires, the last on top, and a selected one over all others. The cards cover them.
    pub fn wires(mut self, wires: &'a [Wire]) -> Self {
        self.wires = wires;
        self
    }

    /// The rectangle around all cards in graph px, which Home fits into the canvas.
    pub fn content(mut self, content: Rect) -> Self {
        self.content = Some(content);
        self
    }

    /// Fills its container with the ground and declares the cards over it. Place each card with
    /// `.absolute().left(x).top(y)` at its graph position. The canvas pans and zooms them, and
    /// whatever is outside it is cut off.
    ///
    /// A gesture changes `view` for the next frame, so the wires and the cards of one frame
    /// always agree. Tools that float over the graph go after the canvas in the same
    /// [`stack`](Ui::stack), outside the closure, where the zoom does not reach them.
    pub fn show<R>(
        self,
        ui: &mut Ui<'_>,
        theme: &SegalTheme,
        view: &mut GraphView,
        cards: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> GraphCanvasResponse<R> {
        const KEYS: [Key; 7] = [Key::Left, Key::Right, Key::Up, Key::Down, Key::PageUp, Key::PageDown, Key::Home];
        let shown = *view;
        let hot = ui.local("graph-wire", || None::<usize>);
        let ((ground, content), whole) =
            ui.stack().fill().overflow_hidden().bg(theme.palette.canvas).children_with_response(|ui| {
                let ground = ui
                    .canvas(Sizing::FILL, Sizing::FILL)
                    .keys(&KEYS)
                    .track_pointer()
                    .aria_role(Role::Canvas)
                    .aria_label(self.label)
                    .aria_value(Percent(shown.zoom))
                    .paint(|p| {
                        paint_graph_grid(p, theme, shown);
                        let lit = |(i, wire): (usize, &Wire)| {
                            let lit = hot == Some(i) && wire.state == WireState::Normal;
                            if lit { wire.state(WireState::Hovered) } else { *wire }
                        };
                        let mut wires: Vec<Wire> = self.wires.iter().enumerate().map(lit).collect();
                        wires.sort_by_key(Wire::layer);
                        for wire in &wires {
                            paint_wire(p, theme, shown, wire);
                        }
                        // The canvas is cut off at its own edge, so its focus ring goes inside.
                        let (ring, (w, h)) = (p.response().focus_ring(), p.size());
                        if ring > 0.0 && w > 4.0 && h > 4.0 {
                            let mut edge = Path::new();
                            edge.rounded_rect(Rect::new(1.0, 1.0, w - 2.0, h - 2.0), 0.0);
                            p.stroke_path(&edge, StrokeStyle::new(2.0), theme.palette.focus.alpha(ring.min(1.0)));
                        }
                    });
                let content = ui.stack().fill().scale(shown.zoom).translate(shown.pan.0, shown.pan.1).children(cards);
                (ground, content)
            });

        let area = whole.rect();
        let scale = ui.subtree_scale();
        let local = |at: (f32, f32)| ((at.0 - area.x) / scale, (at.1 - area.y) / scale);
        let pointer = ui.pointer().map(local);
        let clicked = self.pan(ui, view, &ground, &whole, pointer);
        let now = ui.elapsed();
        // Read in every frame, or CPUI would drop it.
        let before = ui.local_mut(
            "graph-click",
            || None::<Duration>,
            |last| {
                if clicked { last.replace(now) } else { *last }
            },
        );
        let twice = before.is_some_and(|before| now.saturating_sub(before) < DOUBLE_CLICK);
        let double_clicked = clicked && ground.double_clicked() && twice;
        self.zoom(ui, view, &ground, &whole, pointer, (area.w / scale, area.h / scale));

        let wire = pointer.filter(|_| ground.hovered()).and_then(|at| wire_at(self.wires, shown, at));
        if wire != hot {
            ui.local_mut("graph-wire", || None, |kept| *kept = wire);
        }
        if *view != shown || wire != hot {
            ui.request_repaint();
        }
        let pointer = pointer.filter(|_| whole.hovered()).map(|at| shown.to_graph((0.0, 0.0), at));
        GraphCanvasResponse { ground, area, pointer, wire, clicked, double_clicked, content }
    }

    /// Follows a drag, and returns whether the ground was clicked without one.
    fn pan(
        &self,
        ui: &mut Ui<'_>,
        view: &mut GraphView,
        ground: &Response,
        whole: &Response,
        pointer: Option<(f32, f32)>,
    ) -> bool {
        let mut pan = ui.local("graph-pan", || None::<Pan>);
        let input = ui.input();
        let (middle_pressed, middle_down) = (input.middle_pressed, input.middle_down);
        let mut clicked = ground.clicked();
        let still_down = pan.is_some_and(|held| if held.middle { middle_down } else { ground.pressed() });
        match (pan, pointer) {
            (Some(held), Some(at)) if still_down => {
                let by = (at.0 - held.from.0, at.1 - held.from.1);
                let moved = held.moved || by.0.hypot(by.1) >= DRAG_THRESHOLD;
                if moved {
                    view.pan = (held.pan.0 + by.0, held.pan.1 + by.1);
                    ui.set_cursor(cpui::CursorIcon::Grabbing);
                }
                pan = Some(Pan { moved, ..held });
            }
            // The pointer left the window and may come back with the button still down.
            (Some(_), None) if still_down => {}
            (Some(held), _) => {
                clicked &= !held.moved;
                pan = None;
            }
            (None, Some(from)) if ground.pressed() || (middle_pressed && whole.hovered()) => {
                pan = Some(Pan { from, pan: view.pan, moved: false, middle: !ground.pressed() });
            }
            _ => {}
        }
        ui.local_mut("graph-pan", || None, |kept| *kept = pan);
        for (key, by) in
            [(Key::Left, (1.0, 0.0)), (Key::Right, (-1.0, 0.0)), (Key::Up, (0.0, 1.0)), (Key::Down, (0.0, -1.0))]
        {
            if ui.key_pressed_on(ground, key) {
                view.pan = (view.pan.0 + by.0 * GRAPH_PAN_STEP, view.pan.1 + by.1 * GRAPH_PAN_STEP);
            }
        }
        clicked
    }

    fn zoom(
        &self,
        ui: &mut Ui<'_>,
        view: &mut GraphView,
        ground: &Response,
        whole: &Response,
        pointer: Option<(f32, f32)>,
        size: (f32, f32),
    ) {
        if let Some(pinch) = ui.pinch_on(whole) {
            *view = view.zoomed(pinch.factor, pinch.center);
        } else if let Some(at) = pointer.filter(|_| whole.hovered()) {
            let input = ui.input();
            let (x, y) = (input.scroll_x, input.scroll);
            if input.scroll_notches && y != 0.0 {
                *view = view.zoomed(2f32.powf(-y / WHEEL_DOUBLING), at);
            } else if x != 0.0 || y != 0.0 {
                view.pan = (view.pan.0 - x, view.pan.1 - y);
            }
        }
        let middle = (size.0 / 2.0, size.1 / 2.0);
        if ui.key_pressed_on(ground, Key::PageUp) {
            *view = view.zoomed(GRAPH_ZOOM_STEP, middle);
        }
        if ui.key_pressed_on(ground, Key::PageDown) {
            *view = view.zoomed(1.0 / GRAPH_ZOOM_STEP, middle);
        }
        if ui.key_pressed_on(ground, Key::Home) {
            *view = self.content.map_or_else(GraphView::default, |content| GraphView::fit(content, size));
        }
    }
}

/// A zoom in words: `100%`.
struct Percent(f32);

impl Display for Percent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.0}%", self.0 * 100.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{App, Context, Offscreen};

    #[test]
    fn a_point_goes_to_the_window_and_back_and_stays_put_while_zooming() {
        let (origin, view) = ((10., 20.), GraphView { pan: (30., -5.), zoom: 2. });
        assert_eq!(view.to_window(origin, (8., 9.)), (56., 33.));
        assert_eq!(view.to_graph(origin, (56., 33.)), (8., 9.));
        for factor in [GRAPH_ZOOM_STEP, 1. / GRAPH_ZOOM_STEP, 100., 0.001] {
            let next = view.zoomed(factor, (46., 13.));
            assert!((GRAPH_ZOOM_MIN..=GRAPH_ZOOM_MAX).contains(&next.zoom));
            let (x, y) = next.to_window(origin, (8., 9.));
            assert!((x - 56.).abs() < 1e-3 && (y - 33.).abs() < 1e-3, "{factor}: {x} {y}");
        }
    }

    #[test]
    fn fit_centers_the_content_with_its_padding_and_never_enlarges_it() {
        let size = (800., 600.);
        let wide = GraphView::fit(Rect::new(-100., 50., 1504., 200.), size);
        assert_eq!(wide.zoom, 0.5);
        assert_eq!(wide.to_window((0., 0.), (-100., 150.)), (24., 300.));
        assert_eq!(wide.to_window((0., 0.), (1404., 150.)), (776., 300.));
        let small = GraphView::fit(Rect::new(0., 0., 100., 100.), size);
        assert_eq!((small.zoom, small.pan), (1., (350., 250.)));
        assert_eq!(GraphView::fit(Rect::new(0., 0., 1e6, 1e6), size).zoom, GRAPH_ZOOM_MIN);
        // Nothing to fit, or nowhere to fit it.
        assert_eq!(GraphView::fit(Rect::default(), size), GraphView::default());
        assert_eq!(GraphView::fit(Rect::new(0., 0., 9., 9.), (0., 0.)), GraphView::default());
    }

    #[test]
    fn reveal_moves_only_as_far_as_the_part_needs() {
        let (view, size) = (GraphView { pan: (0., 0.), zoom: 2. }, (400., 300.));
        assert_eq!(view.revealed(Rect::new(20., 20., 50., 50.), size), view, "already shown");
        assert_eq!(view.revealed(Rect::new(300., 20., 50., 50.), size).pan, (400. - 24. - 700., 0.));
        assert_eq!(view.revealed(Rect::new(-50., 20., 50., 50.), size).pan, (124., 0.));
        // Too large to show whole: the start wins.
        assert_eq!(view.revealed(Rect::new(0., 100., 500., 20.), size).to_window((0., 0.), (0., 0.)).0, 24.);
    }

    #[test]
    fn a_wire_is_hit_on_its_course_and_not_beside_it() {
        let color = Color::hex(0xffffff);
        let view = GraphView::default();
        for shape in [WireShape::Angled, WireShape::Curved] {
            let wire = Wire::new((0., 0.), (200., 100.), color).shape(shape);
            assert!(wire.distance(view, (100., 50.)) < 0.5, "{shape:?}");
            assert!(wire.distance(view, (6., 1.)) < 1.5, "{shape:?} leaves level");
            assert!(wire.distance(view, (100., 0.)) > WIRE_HIT_DISTANCE, "{shape:?}");
            // A wire of no length can still be hit.
            let dot = Wire::new((5., 5.), (5., 5.), color).shape(shape);
            assert!(dot.distance(view, (5., 5.)).is_finite());
        }
        let wires = [Wire::new((0., 0.), (200., 0.), color), Wire::new((0., 20.), (200., 20.), color)];
        assert_eq!(wire_at(&wires, view, (100., 4.)), Some(0));
        assert_eq!(wire_at(&wires, view, (100., 10.)), Some(1), "the one on top");
        assert_eq!(wire_at(&wires, view, (100., 33.)), None);
        // The reach is in window px, so it does not shrink with the graph.
        let far = GraphView { pan: (0., 0.), zoom: 0.25 };
        assert_eq!(wire_at(&wires[..1], far, (25., 11.)), Some(0));
    }

    /// The last two: a button over the ground that goes away when pressed, and double clicks.
    struct Graph(SegalTheme, GraphView, Vec<Wire>, bool, Option<usize>, bool, usize);
    impl App for Graph {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            let graph = GraphCanvas::new("Graph").wires(&self.2).content(Rect::new(0., 0., 800., 100.));
            let shown = graph.show(ui, &self.0, &mut self.1, |ui| {
                ui.column().absolute().left(200).top(100).children(|ui| ui.button("Card").response())
            });
            self.3 |= shown.clicked;
            self.4 = shown.wire;
            self.6 += usize::from(shown.double_clicked);
            if self.5 {
                let place = ui.row().absolute().left(280).top(180);
                self.5 = !place.children(|ui| ui.button("Close").w(60).clicked());
            }
        }
    }

    struct Stage(Context, Offscreen, Graph);
    impl Stage {
        fn new() -> Self {
            let theme = SegalTheme::default().with_reduced_motion(true);
            let mut ctx = Context::new(theme.to_cpui_theme());
            ctx.set_window_focused(true);
            let wires = vec![Wire::new((20., 40.), (180., 40.), theme.palette.text)];
            let graph = Graph(theme, GraphView::default(), wires, false, None, false, 0);
            let mut stage = Self(ctx, Offscreen::new(400., 300., 1.).unwrap(), graph);
            stage.frame();
            stage
        }
        fn frame(&mut self) {
            for _ in 0..3 {
                self.0.frame(&mut self.1, &mut self.2);
            }
        }
        fn point(&mut self, at: (f32, f32)) {
            self.0.input.pointer = Some(at);
            self.frame();
        }
        fn press(&mut self, down: bool) {
            (self.0.input.down, self.0.input.pressed, self.0.input.released) = (down, down, !down);
            self.frame();
        }
        fn key(&mut self, key: Key) {
            self.0.input.keys.push(key);
            self.frame();
        }
        fn card(&self) -> Rect {
            let nodes = self.0.accessibility().nodes;
            let b = nodes.iter().find(|(_, n)| n.label() == Some("Card")).unwrap().1.bounds().unwrap();
            Rect::new(b.x0 as f32, b.y0 as f32, b.width() as f32, b.height() as f32)
        }
    }

    #[test]
    fn a_drag_on_the_ground_pans_and_is_not_a_click() {
        let mut s = Stage::new();
        let before = s.card();
        s.point((300., 200.));
        s.press(true);
        s.point((340., 170.));
        s.press(false);
        assert_eq!(s.2.1.pan, (40., -30.));
        assert!(!s.2.3, "a pan is not a click");
        assert_eq!((s.card().x, s.card().y), (before.x + 40., before.y - 30.));
        // A press that stays within the threshold is a click, and moves nothing.
        s.press(true);
        s.point((342., 171.));
        s.press(false);
        assert_eq!(s.2.1.pan, (40., -30.));
        assert!(s.2.3);
    }

    #[test]
    fn a_double_click_needs_both_clicks_on_the_ground() {
        let mut s = Stage::new();
        let click = |s: &mut Stage| {
            s.point((300., 200.));
            s.press(true);
            s.press(false);
        };
        click(&mut s);
        assert_eq!(s.2.6, 0);
        click(&mut s);
        assert_eq!(s.2.6, 1);
        let mut s = Stage::new();
        s.2.5 = true;
        s.frame();
        click(&mut s);
        assert!(!s.2.5, "the first click went to the button");
        click(&mut s);
        assert_eq!((s.2.3, s.2.6), (true, 0));
    }

    #[test]
    fn the_wheel_zooms_around_the_pointer_and_a_trackpad_pans() {
        let mut s = Stage::new();
        s.point((100., 120.));
        let under = s.2.1.to_graph((0., 0.), (100., 120.));
        (s.0.input.scroll, s.0.input.scroll_notches) = (-WHEEL_DOUBLING, true);
        s.frame();
        assert!((s.2.1.zoom - 2.).abs() < 0.01, "{:?}", s.2.1);
        let after = s.2.1.to_graph((0., 0.), (100., 120.));
        assert!((under.0 - after.0).abs() < 0.01 && (under.1 - after.1).abs() < 0.01);
        let pan = s.2.1.pan;
        (s.0.input.scroll, s.0.input.scroll_x, s.0.input.scroll_notches) = (30., 10., false);
        s.frame();
        assert_eq!(s.2.1.pan, (pan.0 - 10., pan.1 - 30.));
        // A card under the pointer does not stop the zoom.
        s.2.1 = GraphView::default();
        s.frame();
        let card = s.card();
        s.point((card.x + 5., card.y + 5.));
        (s.0.input.scroll, s.0.input.scroll_x, s.0.input.scroll_notches) = (-WHEEL_DOUBLING, 0., true);
        s.frame();
        assert!((s.2.1.zoom - 2.).abs() < 0.01);
    }

    #[test]
    fn the_keyboard_pans_zooms_and_fits() {
        let mut s = Stage::new();
        s.key(Key::Tab);
        let tree = s.0.accessibility();
        let focused = &tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap().1;
        assert_eq!((focused.label(), focused.value()), (Some("Graph"), Some("100%")));
        s.key(Key::Right);
        assert_eq!(s.2.1.pan, (-GRAPH_PAN_STEP, 0.));
        s.key(Key::PageUp);
        assert_eq!(s.2.1.zoom, GRAPH_ZOOM_STEP);
        s.key(Key::PageDown);
        assert_eq!(s.2.1.zoom, 1.);
        s.key(Key::Home);
        assert_eq!(s.2.1, GraphView::fit(Rect::new(0., 0., 800., 100.), (400., 300.)));
    }

    #[test]
    fn the_pointer_finds_a_wire_but_not_through_a_card() {
        let mut s = Stage::new();
        s.point((100., 44.));
        assert_eq!(s.2.4, Some(0));
        s.point((100., 80.));
        assert_eq!(s.2.4, None);
        let card = s.card();
        s.2.2[0] = Wire::new((0., card.y + 5.), (400., card.y + 5.), s.2.0.palette.text);
        s.point((card.x + 5., card.y + 5.));
        assert_eq!(s.2.4, None);
    }
}
