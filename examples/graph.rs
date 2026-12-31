//! A node graph screen made of Segal's parts alone, for a made-up photo pipeline.
//!
//! Synthetic data only: nothing is read, written or processed. The example owns the graph and
//! its rules, and Segal draws it and reports what the user does.
//! Run with `cargo run --locked --example graph`.
use std::time::Duration;

use cpui::{App, IconName, Key, Options, Rect, Ui};
use segal_cpui::cpui;
use segal_cpui::graph_canvas::GRAPH_ZOOM_STEP;
use segal_cpui::node_card::*;
use segal_cpui::*;

/// Below this zoom the text of a card is under 9 px, and the card leaves it out.
const DETAIL_ZOOM: f32 = 0.75;
/// How far one press of an arrow key moves a card, in graph px.
const NUDGE: f32 = 8.;
const DRAG_THRESHOLD: f32 = 4.;
const STEP_TIME: Duration = Duration::from_millis(900);
const WINDOW: (u32, u32) = (1600, 900);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Data {
    Image,
    Mask,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Setting {
    Number { value: f32, range: (f32, f32), step: f32, decimals: usize },
    Choice { value: usize, options: &'static [&'static str] },
}
use Setting::{Choice, Number};

impl Setting {
    fn field(&self) -> CardField {
        match self {
            Number { .. } => CardField::Number,
            Choice { .. } => CardField::Words,
        }
    }
}

type Ports = &'static [(&'static str, Data)];

struct Kind {
    name: &'static str,
    about: &'static str,
    group: &'static str,
    icon: IconName,
    aliases: &'static [&'static str],
    inputs: Ports,
    outputs: Ports,
    settings: &'static [(&'static str, Setting)],
}

const IMAGE: Ports = &[("Image", Data::Image)];
const KINDS: &[Kind] = &[
    Kind {
        name: "Load image",
        about: "Read a photo from the shoot",
        group: "Files",
        icon: IconName::Image,
        aliases: &["open", "import"],
        inputs: &[],
        outputs: IMAGE,
        settings: &[("Photo", Choice { value: 0, options: &["Mug front", "Mug side", "Mug detail"] })],
    },
    Kind {
        name: "Resize",
        about: "Change the pixel size",
        group: "Geometry",
        icon: IconName::Expand,
        aliases: &["scale"],
        inputs: IMAGE,
        outputs: IMAGE,
        settings: &[
            ("Long edge", Number { value: 1600., range: (16., 8192.), step: 16., decimals: 0 }),
            ("Filter", Choice { value: 2, options: &["Nearest", "Bilinear", "Lanczos"] }),
        ],
    },
    Kind {
        name: "Crop",
        about: "Cut the edges off",
        group: "Geometry",
        icon: IconName::Crop,
        aliases: &["trim"],
        inputs: IMAGE,
        outputs: IMAGE,
        settings: &[("Ratio", Choice { value: 0, options: &["1:1", "4:3", "16:9"] })],
    },
    Kind {
        name: "Vignette mask",
        about: "Select the corners of the photo",
        group: "Masks",
        icon: IconName::Circle,
        aliases: &["corner"],
        inputs: &[],
        outputs: &[("Mask", Data::Mask)],
        settings: &[
            ("Radius", Number { value: 0.7, range: (0., 1.), step: 0.05, decimals: 2 }),
            ("Softness", Number { value: 0.4, range: (0., 1.), step: 0.05, decimals: 2 }),
        ],
    },
    Kind {
        name: "Adjust light",
        about: "Brighten or darken the photo",
        group: "Color",
        icon: IconName::Sun,
        aliases: &["exposure", "brightness"],
        inputs: &[("Image", Data::Image), ("Mask", Data::Mask)],
        outputs: IMAGE,
        settings: &[
            ("Exposure", Number { value: 0.3, range: (-3., 3.), step: 0.1, decimals: 1 }),
            ("Contrast", Number { value: 1.1, range: (0., 2.), step: 0.1, decimals: 1 }),
        ],
    },
    Kind {
        name: "Export",
        about: "Write the result to a file",
        group: "Files",
        icon: IconName::Download,
        aliases: &["save"],
        inputs: IMAGE,
        outputs: &[],
        settings: &[
            ("Format", Choice { value: 0, options: &["JPEG", "PNG", "WebP"] }),
            ("Quality", Number { value: 85., range: (1., 100.), step: 1., decimals: 0 }),
        ],
    },
];
const EXPORT: usize = 5;

#[derive(Clone, Debug, PartialEq)]
struct Node {
    id: u32,
    kind: usize,
    /// The kind's name, with a number where the graph already has one of that kind.
    name: String,
    at: (f32, f32),
    width: f32,
    on: bool,
    open: bool,
    settings: Vec<Setting>,
}

impl Node {
    fn new(id: u32, kind: usize, at: (f32, f32), open: bool) -> Self {
        let settings = KINDS[kind].settings.iter().map(|s| s.1).collect();
        Self { id, kind, name: KINDS[kind].name.into(), at, width: CARD_WIDTH, on: true, open, settings }
    }
    fn kind(&self) -> &'static Kind {
        &KINDS[self.kind]
    }
    fn ports(&self, dir: PortDirection) -> Ports {
        match dir {
            PortDirection::In => self.kind().inputs,
            PortDirection::Out => self.kind().outputs,
        }
    }
    fn fields(&self) -> Vec<CardField> {
        self.settings.iter().map(Setting::field).collect()
    }
    fn rect(&self) -> Rect {
        let ports = card_height(self.kind().inputs.len(), self.kind().outputs.len());
        let body = if self.open { CardSettingsLayout::default().height(&self.fields()) } else { 0. };
        Rect::new(self.at.0, self.at.1, self.width, ports + body)
    }
    fn port(&self, dir: PortDirection, index: usize) -> (f32, f32) {
        let (x, y) = port_center_at(self.width, dir, index);
        (self.at.0 + x, self.at.1 + y)
    }
}

/// From an output port to an input port, each a node and the port's place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Link {
    from: (u32, usize),
    to: (u32, usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Graph {
    nodes: Vec<Node>,
    links: Vec<Link>,
}

impl Graph {
    fn sample() -> Self {
        let nodes = vec![
            Node::new(1, 0, (32., 88.), true),
            Node::new(2, 3, (32., 320.), true),
            Node::new(3, 4, (392., 144.), true),
            Node::new(4, EXPORT, (752., 88.), true),
        ];
        let link = |from, to| Link { from: (from, 0), to };
        Self { nodes, links: vec![link(1, (3, 0)), link(2, (3, 1)), link(3, (4, 0))] }
    }
    fn node(&self, id: u32) -> Option<&Node> {
        self.nodes.iter().find(|node| node.id == id)
    }
    fn data(&self, dir: PortDirection, (id, index): (u32, usize)) -> Option<Data> {
        Some(self.node(id)?.ports(dir).get(index)?.1)
    }
    /// An input takes one link, and nothing feeds itself.
    fn accepts(&self, link: Link) -> bool {
        let (from, to) = (self.data(PortDirection::Out, link.from), self.data(PortDirection::In, link.to));
        from.is_some() && from == to && !self.feeds(link.to.0, link.from.0)
    }
    /// Whether the output of `from` reaches `to`, or they are the same.
    fn feeds(&self, from: u32, to: u32) -> bool {
        from == to || self.links.iter().any(|link| link.from.0 == from && self.feeds(link.to.0, to))
    }
    fn connect(&mut self, link: Link) {
        self.links.retain(|old| old.to != link.to);
        self.links.push(link);
    }
    /// The first input is the one a node cannot do without.
    fn lacks_input(&self, node: &Node) -> bool {
        node.on && !node.kind().inputs.is_empty() && !self.links.iter().any(|link| link.to == (node.id, 0))
    }
    fn set_width(&mut self, id: u32, width: f32) {
        self.nodes.iter_mut().filter(|node| node.id == id).for_each(|node| node.width = width);
    }
    fn remove(&mut self, id: u32) {
        self.nodes.retain(|node| node.id != id);
        self.links.retain(|link| link.from.0 != id && link.to.0 != id);
    }
    /// The rectangle around all cards.
    fn bounds(&self) -> Rect {
        let mut all = self.nodes.iter().map(Node::rect);
        let Some(first) = all.next() else { return Rect::default() };
        let (x0, y0, x1, y1) = all
            .fold((first.x, first.y, first.x + first.w, first.y + first.h), |(x0, y0, x1, y1), r| {
                (x0.min(r.x), y0.min(r.y), x1.max(r.x + r.w), y1.max(r.y + r.h))
            });
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Selection {
    #[default]
    None,
    Node(u32),
    Link(Link),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Card { id: u32, grab: (f32, f32), before: (f32, f32), moved: bool },
    Width { id: u32, grab: f32, before: f32 },
    Wire { node: u32, dir: PortDirection, index: usize },
}

/// What a card asks for. The screen carries it out once every card is declared.
enum Ask {
    Press(u32, CardHitZone),
    Select(u32),
    Details(u32),
    Nudge(u32, (f32, f32)),
    Delete(u32),
    Reveal(u32),
}

struct Workflow {
    name: String,
    graph: Graph,
    past: Vec<Graph>,
    view: GraphView,
    /// When the run began. It ends by itself.
    running: Option<Duration>,
    /// The graph is as it was when a run finished.
    finished: bool,
}

impl Workflow {
    fn new(name: String, graph: Graph, zoom: f32) -> Self {
        let view = GraphView { pan: (0., 0.), zoom };
        Self { name, graph, past: vec![], view, running: None, finished: false }
    }
    /// Call before a change the user can undo.
    fn keep(&mut self) {
        self.past.push(self.graph.clone());
        self.finished = false;
    }
}

struct Screen {
    scale: i64,
    reduced_motion: bool,
    workflows: Vec<Workflow>,
    current: usize,
    next: u32,
    selection: Selection,
    details: bool,
    drag: Option<Drag>,
    /// Where the canvas was in the last frame.
    area: Rect,
    catalog: CommandList<usize>,
    /// Where the next node goes, or the middle of the canvas.
    place: Option<(f32, f32)>,
    confirm: Option<u32>,
    curved: bool,
}

impl Screen {
    fn new(scale: i64) -> Self {
        let zoom = scale as f32 / 100.;
        Self {
            scale,
            reduced_motion: false,
            workflows: vec![
                Workflow::new("Product photos".into(), Graph::sample(), zoom),
                Workflow::new("Contact sheet".into(), Graph::default(), zoom),
            ],
            current: 0,
            next: 100,
            selection: Selection::Node(3),
            details: true,
            drag: None,
            area: Rect::default(),
            catalog: CommandList::default(),
            place: None,
            confirm: None,
            curved: false,
        }
    }

    fn theme(&self) -> SegalTheme {
        SegalTheme::default().with_ui_scaling(self.scale).with_reduced_motion(self.reduced_motion)
    }

    fn flow(&mut self) -> &mut Workflow {
        &mut self.workflows[self.current]
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme, compact: bool) {
        let width = if compact { sidebar_compact_width(theme) } else { sidebar_width(theme) };
        let mut current = self.current;
        let entries = |ui: &mut Ui<'_>| {
            for (i, flow) in self.workflows.iter().enumerate() {
                let entry =
                    SidebarEntry { label: &flow.name, name: &flow.name, icon: Some(IconName::Diagram), compact };
                ui.key(i, |ui| sidebar_entry(ui, theme, &mut current, i, entry));
            }
        };
        let add = sidebar(ui, theme, "Workflows", width, |ui| {
            if compact {
                sidebar_group_rule(ui, theme, "Workflows", entries);
                let icon = Some(IconName::Plus);
                let entry = SidebarEntry { label: "", name: "New workflow", icon, compact };
                sidebar_action(ui, theme, entry, "New workflow").1
            } else {
                sidebar_group_with_action(ui, theme, "Workflows", (IconName::Plus, "New workflow"), entries).0.clicked()
            }
        });
        if add {
            current = self.workflows.len();
            let name = format!("Workflow {}", current + 1);
            self.workflows.push(Workflow::new(name, Graph::default(), self.scale as f32 / 100.));
        }
        if current != self.current {
            (self.current, self.selection, self.drag) = (current, Selection::None, None);
        }
    }

    fn port_state(&self, node: u32, dir: PortDirection, index: usize) -> PortVisualState {
        let Some(Drag::Wire { node: from, dir: side, index: port }) = self.drag else {
            return PortVisualState::Normal;
        };
        if (from, side, port) == (node, dir, index) {
            return PortVisualState::Normal;
        }
        let graph = &self.workflows[self.current].graph;
        match join((from, side, port), (node, dir, index)) {
            Some(link) if graph.accepts(link) => PortVisualState::Compatible,
            _ => PortVisualState::Incompatible,
        }
    }

    fn card(&mut self, ui: &mut Ui<'_>, at: usize, detail: bool, asks: &mut Vec<Ask>) {
        let theme = self.theme();
        let node = self.workflows[self.current].graph.nodes[at].clone();
        let (id, kind) = (node.id, node.kind());
        let ports = |dir| {
            let port = |(index, &(label, data)): (usize, &(&'static str, Data))| CardPortSpec {
                id: label,
                label,
                color: color(&theme, data),
                state: self.port_state(id, dir, index),
                multi: false,
            };
            node.ports(dir).iter().enumerate().map(port).collect::<Vec<_>>()
        };
        let (inputs, outputs) = (ports(PortDirection::In), ports(PortDirection::Out));
        let missing = self.workflows[self.current].graph.lacks_input(&node);
        let working = self.step(ui).is_some_and(|step| step == at);
        let (mark, status) = match () {
            () if !node.on => (ItemMark::Off, "Off"),
            () if missing => (ItemMark::Attention, "Connect an image"),
            () if working => (ItemMark::Running, "Working"),
            () => (ItemMark::Stopped, "Ready"),
        };
        let spec = CardFrameSpec {
            width: node.width,
            title: &node.name,
            icon_color: theme.palette.primary,
            confirmed: None,
            toggle_on: node.on,
            inactive_dimmed: !node.on,
            selected: self.selection == Selection::Node(id),
            multi_selected: false,
            hovered: false,
            focused: false,
            resize_active: matches!(self.drag, Some(Drag::Width { id: held, .. }) if held == id),
            show_detail: detail,
            mark,
            turn: mark_turn(ui, &theme, mark),
            status_text: status,
            level_meter: None,
            in_ports: &inputs,
            out_ports: &outputs,
            settings: None,
        };
        let icon = |p: &mut cpui::Painter<'_>, (x, y): (f32, f32), color| {
            p.icon(kind.icon, Rect::new(x - 9., y - 9., 18., 18.), color);
        };
        const KEYS: [Key; 8] =
            [Key::Space, Key::Enter, Key::Delete, Key::Backspace, Key::Left, Key::Right, Key::Up, Key::Down];
        let (on, settings) = (format!("Use {}", node.name), format!("{} settings", node.name));
        let mut next = node.clone();
        let fields = next.fields();
        let card = NodeCard::new(&spec, &on).keys(&KEYS).settings(&settings, &fields, &mut next.open);
        let shown = card.show(ui, &theme, icon, |ui, theme, layout| {
            card_settings_rows(ui, theme, layout, kind, &node.name, node.width, &mut next.settings)
        });
        next.on = shown.switched.unwrap_or(node.on);
        let open_details = shown.settings == Some(true);
        self.edit(at, next);

        let card = shown.card;
        if let Some(zone) = shown.zone.filter(|_| card.pressed() && ui.input().pressed) {
            asks.push(Ask::Press(id, zone));
        }
        if let Some(cursor) = shown.zone.and_then(CardHitZone::cursor) {
            ui.set_cursor(cursor);
        }
        if open_details || card.double_clicked() || ui.key_pressed_on(&card, Key::Enter) {
            asks.push(Ask::Details(id));
        }
        if ui.key_pressed_on(&card, Key::Space) {
            asks.push(Ask::Select(id));
        }
        if ui.key_pressed_on(&card, Key::Delete) || ui.key_pressed_on(&card, Key::Backspace) {
            asks.push(Ask::Delete(id));
        }
        for (key, by) in [(Key::Left, (-1., 0.)), (Key::Right, (1., 0.)), (Key::Up, (0., -1.)), (Key::Down, (0., 1.))] {
            if ui.key_pressed_on(&card, key) {
                asks.push(Ask::Nudge(id, (by.0 * NUDGE, by.1 * NUDGE)));
            }
        }
        // The keyboard just arrived, so bring the card to where it can be seen.
        let ring = card.focus_ring() > 0.;
        if ring && !ui.local_mut("ring", || false, |was| std::mem::replace(was, ring)) {
            asks.push(Ask::Reveal(id));
        } else if !ring {
            ui.local_mut("ring", || false, |was| *was = false);
        }
    }

    /// Puts an edited node back. Turning it on or off and its settings can be undone, and
    /// folding the settings is not an edit.
    fn edit(&mut self, at: usize, next: Node) {
        let flow = self.flow();
        let now = &flow.graph.nodes[at];
        if (now.on, &now.settings) != (next.on, &next.settings) {
            flow.keep();
        }
        flow.graph.nodes[at] = next;
    }

    fn canvas(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let flow = &self.workflows[self.current];
        let (mut view, name) = (flow.view, flow.name.clone());
        let shape = if self.curved { WireShape::Curved } else { WireShape::Angled };
        let pointer = ui.pointer().map(|at| view.to_graph((self.area.x, self.area.y), at));
        let mut wires: Vec<Wire> = flow.graph.links.iter().filter_map(|link| self.wire(theme, *link)).collect();
        if let (Some(Drag::Wire { node, dir, index }), Some(at)) = (self.drag, pointer)
            && let Some(node) = flow.graph.node(node)
        {
            let (port, ink) = (node.port(dir, index), color(theme, node.ports(dir)[index].1));
            let (from, to) = if dir == PortDirection::Out { (port, at) } else { (at, port) };
            wires.push(Wire::new(from, to, ink).state(WireState::Draft));
        }
        let wires: Vec<Wire> = wires.into_iter().map(|wire| wire.shape(shape)).collect();
        let bounds = flow.graph.bounds();
        let mut asks = vec![];
        let detail = view.zoom >= DETAIL_ZOOM;
        let graph = GraphCanvas::new(&name).wires(&wires).content(bounds);
        let shown = graph.show(ui, theme, &mut view, |ui| {
            for at in 0..self.workflows[self.current].graph.nodes.len() {
                let node = &self.workflows[self.current].graph.nodes[at];
                let (id, (x, y)) = (node.id, node.at);
                ui.key(id, |ui| {
                    let place = ui.row().absolute().left(x - PORT_OVERHANG).top(y);
                    place.children(|ui| self.card(ui, at, detail, &mut asks));
                });
            }
        });
        self.area = shown.area;
        self.flow().view = view;
        if shown.clicked {
            let links = &self.workflows[self.current].graph.links;
            let link = shown.wire.and_then(|i| links.get(i)).copied();
            self.selection = link.map_or(Selection::None, Selection::Link);
        }
        if shown.double_clicked && shown.wire.is_none() {
            self.open_catalog(ui, shown.pointer);
        }
        let delete = ui.key_pressed_on(&shown.ground, Key::Delete) || ui.key_pressed_on(&shown.ground, Key::Backspace);
        if delete {
            self.delete_selection(ui);
        }
        for ask in asks {
            self.answer(ui, ask, pointer);
        }
        self.follow_drag(ui, pointer);
    }

    fn wire(&self, theme: &SegalTheme, link: Link) -> Option<Wire> {
        let graph = &self.workflows[self.current].graph;
        let (from, to) = (graph.node(link.from.0)?, graph.node(link.to.0)?);
        let ink = color(theme, graph.data(PortDirection::Out, link.from)?);
        let wire = Wire::new(from.port(PortDirection::Out, link.from.1), to.port(PortDirection::In, link.to.1), ink);
        let chosen = self.selection == Selection::Link(link);
        Some(wire.state(match self.drag {
            Some(Drag::Wire { .. }) => WireState::Faded,
            _ if chosen => WireState::Selected,
            _ => WireState::Normal,
        }))
    }

    fn answer(&mut self, ui: &mut Ui<'_>, ask: Ask, pointer: Option<(f32, f32)>) {
        let size = (self.area.w, self.area.h);
        match ask {
            Ask::Press(node, CardHitZone::Port { dir, index }) => self.drag = Some(Drag::Wire { node, dir, index }),
            Ask::Press(id, CardHitZone::Resize) => {
                self.selection = Selection::Node(id);
                if let (Some(at), Some(before)) = (pointer, self.flow().graph.node(id).map(|node| node.width)) {
                    self.drag = Some(Drag::Width { id, grab: at.0 - before, before });
                }
            }
            Ask::Press(id, _) => {
                self.selection = Selection::Node(id);
                if let (Some(at), Some(node)) = (pointer, self.flow().graph.node(id)) {
                    let grab = (at.0 - node.at.0, at.1 - node.at.1);
                    self.drag = Some(Drag::Card { id, grab, before: node.at, moved: false });
                }
            }
            Ask::Select(id) => self.selection = Selection::Node(id),
            Ask::Details(id) => (self.selection, self.details) = (Selection::Node(id), true),
            Ask::Delete(id) => {
                self.selection = Selection::Node(id);
                self.delete_selection(ui);
            }
            Ask::Nudge(id, by) => {
                let flow = self.flow();
                flow.keep();
                if let Some(node) = flow.graph.nodes.iter_mut().find(|node| node.id == id) {
                    node.at = (node.at.0 + by.0, node.at.1 + by.1);
                    flow.view = flow.view.revealed(node.rect(), size);
                }
            }
            Ask::Reveal(id) => {
                let flow = self.flow();
                if let Some(node) = flow.graph.node(id) {
                    flow.view = flow.view.revealed(node.rect(), size);
                }
            }
        }
        ui.request_repaint();
    }

    fn follow_drag(&mut self, ui: &mut Ui<'_>, pointer: Option<(f32, f32)>) {
        let Some(drag) = self.drag else { return };
        ui.request_repaint();
        let zoom = self.flow().view.zoom;
        let graph = &mut self.workflows[self.current].graph;
        if ui.take_key(Key::Escape) {
            // The user gave the drag up: everything is as before.
            match drag {
                Drag::Card { id, before, moved: true, .. } => {
                    graph.nodes.iter_mut().filter(|node| node.id == id).for_each(|node| node.at = before);
                    self.flow().past.pop();
                }
                Drag::Width { id, before, .. } => graph.set_width(id, before),
                _ => {}
            }
            self.drag = None;
            return;
        }
        match drag {
            Drag::Card { id, grab, before, moved } => {
                if let Some(at) = pointer {
                    let to = (at.0 - grab.0, at.1 - grab.1);
                    let far = (to.0 - before.0).hypot(to.1 - before.1) * zoom >= DRAG_THRESHOLD;
                    if far && !moved {
                        self.flow().keep();
                        self.drag = Some(Drag::Card { id, grab, before, moved: true });
                    }
                    if far || moved {
                        let graph = &mut self.flow().graph;
                        graph.nodes.iter_mut().filter(|node| node.id == id).for_each(|node| node.at = to);
                        ui.set_cursor(cpui::CursorIcon::Grabbing);
                    }
                }
            }
            Drag::Width { id, grab, before } => {
                if let Some(at) = pointer {
                    graph.set_width(id, (at.0 - grab).clamp(CARD_WIDTH, 2. * CARD_WIDTH));
                    ui.set_cursor(cpui::CursorIcon::ResizeHorizontal);
                }
                let after = graph.node(id).map_or(before, |node| node.width);
                if !ui.input().down && after != before {
                    graph.set_width(id, before);
                    let flow = self.flow();
                    flow.keep();
                    flow.graph.set_width(id, after);
                }
            }
            Drag::Wire { node, dir, index } if !ui.input().down => {
                let link = pointer.and_then(|at| port_at(graph, at)).and_then(|to| join((node, dir, index), to));
                if let Some(link) = link.filter(|&link| graph.accepts(link)) {
                    let flow = self.flow();
                    flow.keep();
                    flow.graph.connect(link);
                    self.selection = Selection::Link(link);
                }
            }
            Drag::Wire { .. } => {}
        }
        if !ui.input().down {
            self.drag = None;
        }
    }

    fn open_catalog(&mut self, ui: &mut Ui<'_>, at: Option<(f32, f32)>) {
        self.place = at;
        self.catalog.reset();
        ui.open_dialog("add");
    }

    fn delete_selection(&mut self, ui: &mut Ui<'_>) {
        match self.selection {
            Selection::Node(id) if self.connections(id) > 0 => {
                self.confirm = Some(id);
                ui.open_dialog("delete");
            }
            Selection::Node(id) => self.delete(id),
            Selection::Link(link) => {
                let flow = self.flow();
                flow.keep();
                flow.graph.links.retain(|old| *old != link);
                self.selection = Selection::None;
            }
            Selection::None => {}
        }
    }

    fn connections(&self, id: u32) -> usize {
        self.workflows[self.current].graph.links.iter().filter(|link| link.from.0 == id || link.to.0 == id).count()
    }

    fn delete(&mut self, id: u32) {
        let flow = self.flow();
        flow.keep();
        flow.graph.remove(id);
        self.selection = Selection::None;
    }

    fn undo(&mut self) {
        let flow = self.flow();
        if let Some(before) = flow.past.pop() {
            (flow.graph, flow.finished) = (before, false);
            self.selection = Selection::None;
        }
    }

    fn tools(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let edge = theme.spacing.medium;
        let bounds = self.flow().graph.bounds();
        let (size, middle) = ((self.area.w, self.area.h), (self.area.w / 2., self.area.h / 2.));
        ui.row().absolute().left(edge).top(edge).children(|ui| {
            tool_panel(ui, theme, "Edit", ToolAxis::Horizontal, |ui, tools| {
                if tools.command(ui, IconName::Plus, "Add a node", None).clicked() {
                    self.open_catalog(ui, None);
                }
                let nothing = (self.selection == Selection::None).then_some("Select a node or a connection first");
                if tools.command(ui, IconName::Trash, "Delete", nothing).clicked() {
                    self.delete_selection(ui);
                }
                let first = self.flow().past.is_empty().then_some("Nothing to undo");
                if tools.command(ui, IconName::Undo, "Undo", first).clicked() {
                    self.undo();
                }
            });
        });
        ui.row().absolute().right(edge).bottom(edge).children(|ui| {
            tool_panel(ui, theme, "View", ToolAxis::Vertical, |ui, tools| {
                let zoom = self.flow().view.zoom;
                let largest = (zoom >= graph_canvas::GRAPH_ZOOM_MAX).then_some("This is the largest zoom");
                if tools.command(ui, IconName::Plus, "Zoom in", largest).clicked() {
                    self.flow().view = self.flow().view.zoomed(GRAPH_ZOOM_STEP, middle);
                }
                // The zoom holds the user's scaling, which the number leaves out.
                let factor = self.scale as f32 / 100.;
                let percent = |zoom: f32| format!("{:.0}%", zoom / factor * 100.);
                let longest = percent(graph_canvas::GRAPH_ZOOM_MAX);
                if tools.command_with_value(ui, &percent(zoom), &longest, "Zoom to 100%").clicked() {
                    self.flow().view = self.flow().view.zoomed(factor / zoom, middle);
                }
                let smallest = (zoom <= graph_canvas::GRAPH_ZOOM_MIN).then_some("This is the smallest zoom");
                if tools.command(ui, IconName::Minus, "Zoom out", smallest).clicked() {
                    self.flow().view = self.flow().view.zoomed(1. / GRAPH_ZOOM_STEP, middle);
                }
                tool_panel_divider(ui, theme, ToolAxis::Vertical);
                if tools.command(ui, IconName::Expand, "Fit the graph", None).clicked() {
                    self.flow().view = GraphView::fit(bounds, size);
                }
                tools.toggle(ui, theme, IconName::GitCommit, "Curved connections", &mut self.curved);
            });
        });
    }

    fn details(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme, width: f32) {
        let Selection::Node(id) = self.selection else { return };
        let Some(at) = self.flow().graph.nodes.iter().position(|node| node.id == id) else { return };
        let mut node = self.flow().graph.nodes[at].clone();
        let (kind, title) = (node.kind(), node.name.clone());
        let panel =
            DetailPanel { title: &title, subtitle: Some(kind.about), icon: Some(kind.icon), close: "Close details" };
        let graph = self.flow().graph.clone();
        let mut link = None;
        let content = |ui: &mut Ui<'_>| {
            setting_group(ui, theme, "Settings", |ui| settings_rows(ui, theme, kind, &mut node.settings));
            if !kind.inputs.is_empty() {
                setting_group(ui, theme, "Inputs", |ui| {
                    for (index, (name, _)) in kind.inputs.iter().enumerate() {
                        link = link.or(input_row(ui, theme, &graph, (id, index), name));
                    }
                });
            }
        };
        let (shown, delete) = panel.show_with_footer(ui, theme, width, content, |ui| {
            let button = DangerButton { small: true, ..DangerButton::default() };
            danger_button(ui, theme, "Delete node", button).clicked()
        });
        self.edit(at, node);
        if let Some((to, from)) = link {
            let flow = self.flow();
            flow.keep();
            flow.graph.links.retain(|link| link.to != to);
            flow.graph.links.extend(from.map(|from| Link { from, to }));
        }
        if shown.closed {
            self.details = false;
        }
        if delete {
            self.delete_selection(ui);
        }
    }

    /// The node a run is at.
    fn step(&self, ui: &Ui<'_>) -> Option<usize> {
        let since = ui.elapsed().saturating_sub(self.workflows[self.current].running?);
        Some((since.as_secs_f32() / STEP_TIME.as_secs_f32()) as usize)
    }

    fn bar(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let count = self.flow().graph.nodes.len();
        let step = self.step(ui);
        if step.is_some_and(|step| step >= count) {
            let flow = self.flow();
            (flow.running, flow.finished) = (None, true);
        } else if step.is_some() {
            ui.request_repaint_after(Duration::from_millis(100));
        }
        let step = step.filter(|_| self.flow().running.is_some());
        let graph = &self.flow().graph;
        let lacking = graph.nodes.iter().find(|node| graph.lacks_input(node)).map(|node| node.name.clone());
        let ready = count > 0 && lacking.is_none();
        let finished = self.workflows[self.current].finished;
        let words = match step {
            Some(step) => format!("{}, {} of {count}", self.flow().graph.nodes[step].name, step + 1),
            None if count == 0 => "This workflow is empty".into(),
            None if let Some(name) = lacking => format!("Connect an image to {name} first"),
            None if finished => format!("Finished {count} nodes"),
            None => format!("{count} nodes, ready to run"),
        };
        let status = |ui: &mut Ui<'_>| {
            if step.is_some() {
                spinner(ui, theme, "Running", SpinnerSize::Small);
            }
            ui.text(words).truncate();
        };
        // Stop goes beside Run, not in its place: a second press of Run must not stop the run.
        let press = |ui: &mut Ui<'_>| {
            let stop = step.is_some() && ui.button("Stop").outline().icon(IconName::Stop).clicked();
            let run = ui.button("Run").primary().icon(IconName::Play).disabled(!ready || step.is_some());
            run.clicked() || stop
        };
        if bottom_bar(ui, theme, "Run", status, press).1 {
            let now = ui.elapsed();
            let flow = self.flow();
            (flow.running, flow.finished) = (step.is_none().then_some(now), false);
            ui.request_repaint();
        }
    }

    fn dialogs(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        let taken = self.flow().graph.nodes.iter().any(|node| node.kind == EXPORT);
        let items: Vec<_> = KINDS
            .iter()
            .enumerate()
            .map(|(id, kind)| CommandItem {
                id,
                label: kind.name,
                detail: kind.about,
                group: kind.group,
                icon: Some(kind.icon),
                aliases: kind.aliases,
                unavailable: (id == EXPORT && taken).then_some("This workflow already has one"),
            })
            .collect();
        let labels = CommandLabels {
            prompt: "Search nodes",
            count: |found, all| format!("{found} of {all}"),
            empty: "No matching node",
            hint: "Try another word.",
            clear: "Clear search",
        };
        let height = (ui.window_size().1 * 0.6).min(400. * self.scale as f32 / 100.);
        let chosen = dialog(ui, theme, "add", "Add a node", |ui| {
            ui.column().w_fill().h(height).children(|ui| self.catalog.show(ui, theme, &items, labels))
        });
        if let Some(kind) = chosen.flatten() {
            ui.close_dialog("add");
            self.add(kind);
        }
        if let Some(id) = self.confirm {
            let links = self.connections(id);
            let name = self.flow().graph.node(id).map_or(String::new(), |node| node.name.clone());
            let lost = if links == 1 { "Its connection goes".into() } else { format!("Its {links} connections go") };
            let words = ConfirmDialog {
                title: &format!("Delete {name}?"),
                description: Some(&format!("{lost} with it. You can undo this.")),
                cancel: "Cancel",
                confirm: "Delete",
                destructive: true,
            };
            if confirm_dialog(ui, theme, "delete", words) {
                self.delete(id);
            }
            if !ui.is_dialog_open("delete") {
                self.confirm = None;
            }
        }
    }

    fn add(&mut self, kind: usize) {
        let id = self.next;
        self.next += 1;
        let (area, place) = (self.area, self.place.take());
        let flow = self.flow();
        let mut node = Node::new(id, kind, (0., 0.), true);
        let size = node.rect();
        node.at = place.unwrap_or_else(|| {
            let (x, y) = flow.view.to_graph((0., 0.), (area.w / 2., area.h / 2.));
            (x - size.w / 2., y - size.h / 2.)
        });
        let same = flow.graph.nodes.iter().filter(|old| old.kind == kind).count();
        if same > 0 {
            node.name = format!("{} {}", node.name, same + 1);
        }
        // A second node at the same spot would hide the first.
        while flow.graph.nodes.iter().any(|old| (old.at.0 - node.at.0).abs() + (old.at.1 - node.at.1).abs() < 16.) {
            node.at = (node.at.0 + 24., node.at.1 + 24.);
        }
        flow.keep();
        flow.graph.nodes.push(node);
        self.selection = Selection::Node(id);
    }

    fn empty(&mut self, ui: &mut Ui<'_>, theme: &SegalTheme) {
        ui.column().absolute().inset(0).center().gap(theme.spacing.medium).children(|ui| {
            ui.text("Add the first node").text_size(theme.typography.heading).font_medium();
            let hint = ui.text("Start with an image, then connect what should happen to it.");
            hint.text_color(theme.palette.description_text);
            if ui.button("Add a node").primary().icon(IconName::Plus).clicked() {
                self.open_catalog(ui, None);
            }
        });
    }
}

/// The link between two ports, whichever end the user began at.
fn join(a: (u32, PortDirection, usize), b: (u32, PortDirection, usize)) -> Option<Link> {
    match (a.1, b.1) {
        (PortDirection::Out, PortDirection::In) => Some(Link { from: (a.0, a.2), to: (b.0, b.2) }),
        (PortDirection::In, PortDirection::Out) => Some(Link { from: (b.0, b.2), to: (a.0, a.2) }),
        _ => None,
    }
}

fn port_at(graph: &Graph, at: (f32, f32)) -> Option<(u32, PortDirection, usize)> {
    graph.nodes.iter().rev().find_map(|node| {
        let (x, y) = (at.0 - node.at.0, at.1 - node.at.1);
        match hit_test_at(node.width, x, y, node.kind().inputs.len(), node.kind().outputs.len()) {
            CardHitZone::Port { dir, index } => Some((node.id, dir, index)),
            _ => None,
        }
    })
}

fn color(theme: &SegalTheme, data: Data) -> cpui::Color {
    match data {
        Data::Image => theme.palette.speaker_c,
        Data::Mask => theme.palette.speaker_b,
    }
}

/// The rows inside an opened card, laid out with [`CardSettingsLayout`].
fn card_settings_rows(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    layout: CardSettingsLayout,
    kind: &Kind,
    title: &str,
    width: f32,
    settings: &mut [Setting],
) -> bool {
    for (&(name, _), setting) in kind.settings.iter().zip(settings) {
        card_setting_row(ui, theme, layout, width, name, setting.field(), |ui| match setting {
            Number { value, range, step, decimals } => {
                card_stepper(ui, |ui| {
                    ui.number_input(value, range.0..=range.1)
                        .step(*step)
                        .decimals(*decimals)
                        .steppers_around()
                        .small()
                        .w_fill()
                        .aria_label(name)
                        .response()
                });
            }
            Choice { value, options } => {
                let options: Vec<_> = options.iter().copied().enumerate().collect();
                ui.select(value, &options).small().w_fill().aria_label(name);
            }
        });
    }
    card_settings_foot(ui, layout, width, "All settings", &format!("{title}: All settings"), true).clicked()
}

/// The rows in the detail panel.
fn settings_rows(ui: &mut Ui<'_>, theme: &SegalTheme, kind: &Kind, settings: &mut [Setting]) {
    for (&(name, _), setting) in kind.settings.iter().zip(settings) {
        property_row(ui, theme, name, |ui| match setting {
            Number { value, range, step, decimals } => {
                let field = NumberField { label: name, range: range.0..=range.1, step: *step, decimals: *decimals };
                field.show(ui, theme, value);
            }
            Choice { value, options } => {
                let options: Vec<_> = options.iter().copied().enumerate().collect();
                ui.select(value, &options).w_fill().aria_label(name);
            }
        });
    }
}

type Source = Option<(u32, usize)>;

/// Connects an input from a list, which needs neither a pointer nor a clear view of the graph.
fn input_row(
    ui: &mut Ui<'_>,
    theme: &SegalTheme,
    graph: &Graph,
    to: (u32, usize),
    name: &str,
) -> Option<((u32, usize), Source)> {
    let mut options: Vec<(Source, String)> = vec![(None, "Not connected".into())];
    for node in &graph.nodes {
        for (index, (port, _)) in node.kind().outputs.iter().enumerate() {
            let from = (node.id, index);
            if graph.accepts(Link { from, to }) {
                let several = node.kind().outputs.len() > 1;
                options.push((Some(from), if several { format!("{}, {port}", node.name) } else { node.name.clone() }));
            }
        }
    }
    let before: Source = graph.links.iter().find(|link| link.to == to).map(|link| link.from);
    let mut from = before;
    property_row(ui, theme, name, |ui| {
        ui.select(&mut from, &options).w_fill().aria_label(format_args!("{name} input"));
    });
    (from != before).then_some((to, from))
}

impl App for Screen {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let theme = self.theme();
        let factor = self.scale as f32 / 100.;
        let window = ui.window_size().0;
        ui.column().fill().children(|ui| {
            ui.row().fill().children(|ui| {
                self.sidebar(ui, &theme, window < 900. * factor);
                let width = detail_panel_width(&theme, window * 0.8);
                let details = self.details && matches!(self.selection, Selection::Node(_));
                // A narrow window has no room for both, so the panel goes over the canvas.
                let beside = window >= 1100. * factor;
                ui.stack().fill().children(|ui| {
                    self.canvas(ui, &theme);
                    if self.flow().graph.nodes.is_empty() {
                        self.empty(ui, &theme);
                    }
                    self.tools(ui, &theme);
                    if details && !beside {
                        let place = ui.row().absolute().right(0).inset_y(0);
                        place.children(|ui| self.details(ui, &theme, width));
                    }
                });
                if details && beside {
                    self.details(ui, &theme, width);
                }
            });
            self.bar(ui, &theme);
        });
        self.dialogs(ui, &theme);
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        Options::new("Segal")
            .size(WINDOW.0, WINDOW.1)
            .theme(SegalTheme::default().to_cpui_theme())
            .fonts(FontConfig::default().to_cpui_font_set()),
        Screen::new(100),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{
        Context, Offscreen,
        accesskit::{Node as Element, Role},
    };

    struct Stage {
        app: Screen,
        ctx: Context,
        target: Offscreen,
        now: std::time::Instant,
    }

    impl Stage {
        fn new(size: (f32, f32), scale: i64) -> Self {
            let mut app = Screen::new(scale);
            // A fixture must not depend on how far an animation got.
            app.reduced_motion = true;
            let mut ctx = Context::new(app.theme().to_cpui_theme());
            ctx.set_window_focused(true);
            // CI redraws the fixtures in docs/node-graph and compares every byte, so they use the
            // font the showcase embeds and never a font of the machine.
            let mut fonts = cpui::FontSet::default();
            fonts.ui = vec![cpui::FontSpec::Bytes(include_bytes!("../assets/showcase-jp.otf"))];
            fonts.mono = fonts.ui.clone();
            let target = Offscreen::with_fonts(size.0, size.1, 1., &fonts).unwrap().with_threads(1).with_hinting(true);
            let mut stage = Self { app, ctx, target, now: std::time::Instant::now() };
            stage.frames();
            stage
        }
        fn frames(&mut self) {
            for _ in 0..4 {
                self.wait(16);
            }
        }
        fn wait(&mut self, ms: u64) {
            self.now += Duration::from_millis(ms);
            self.ctx.input.time = Some(self.now);
            let _ = self.ctx.frame(&mut self.target, &mut self.app);
        }
        fn key(&mut self, key: Key) {
            self.ctx.input.keys.push(key);
            self.frames();
        }
        fn find(&self, role: Role, label: &str) -> Option<Element> {
            let nodes = self.ctx.accessibility().nodes.into_iter();
            nodes.map(|(_, n)| n).find(|n| n.role() == role && n.label().is_some_and(|l| l.contains(label)))
        }
        fn node(&self, role: Role, label: &str) -> Element {
            self.find(role, label).unwrap_or_else(|| {
                let all = self.ctx.accessibility().nodes;
                let names: Vec<_> = all.iter().map(|(_, n)| format!("{:?} {:?}", n.role(), n.label())).collect();
                panic!("missing {role:?} {label} in\n{}", names.join("\n"))
            })
        }
        fn center(&self, role: Role, label: &str) -> (f32, f32) {
            let r = self.node(role, label).bounds().unwrap();
            ((r.x0 + r.x1) as f32 / 2., (r.y0 + r.y1) as f32 / 2.)
        }
        fn focused(&self) -> String {
            let tree = self.ctx.accessibility();
            let node = tree.nodes.into_iter().find(|(id, _)| *id == tree.focus);
            node.and_then(|(_, n)| n.label().map(str::to_owned)).unwrap_or_default()
        }
        fn click(&mut self, role: Role, label: &str) {
            let at = self.center(role, label);
            self.click_at(at);
        }
        fn click_at(&mut self, at: (f32, f32)) {
            self.drag(&[at]);
        }
        /// Presses at the first point, passes the others and lets go at the last.
        fn drag(&mut self, points: &[(f32, f32)]) {
            self.press(points);
            self.release();
        }
        fn press(&mut self, points: &[(f32, f32)]) {
            self.ctx.input.pointer = Some(points[0]);
            self.frames();
            (self.ctx.input.down, self.ctx.input.pressed) = (true, true);
            self.frames();
            for &at in &points[1..] {
                self.ctx.input.pointer = Some(at);
                self.frames();
            }
        }
        fn release(&mut self) {
            (self.ctx.input.down, self.ctx.input.released) = (false, true);
            self.frames();
            self.ctx.input.pointer = None;
            self.frames();
        }
        /// Window px of a point of the graph.
        fn at(&self, at: (f32, f32)) -> (f32, f32) {
            self.app.workflows[self.app.current].view.to_window((self.app.area.x, self.app.area.y), at)
        }
        fn port(&self, id: u32, dir: PortDirection, index: usize) -> (f32, f32) {
            self.at(self.graph().node(id).unwrap().port(dir, index))
        }
        fn header(&self, id: u32) -> (f32, f32) {
            let at = self.graph().node(id).unwrap().at;
            self.at((at.0 + 60., at.1 + 14.))
        }
        fn graph(&self) -> &Graph {
            &self.app.workflows[self.app.current].graph
        }
        fn shot(&self, name: &str) {
            let Ok(dir) = std::env::var("SEGAL_SHOTS") else { return };
            let shot = self.target.snapshot();
            let rgba = shot.pixels.iter().flat_map(|v| {
                let [_, r, g, b] = v.to_be_bytes();
                [r, g, b, 255]
            });
            let bitmap = cpui::Bitmap::from_rgba(shot.width, shot.height, rgba.collect::<Vec<_>>()).unwrap();
            let image = cpui::ClipboardImage::from_bitmap(&bitmap).unwrap();
            std::fs::write(format!("{dir}/{name}.png"), image.png()).unwrap();
        }
    }

    const WIDE: (f32, f32) = (WINDOW.0 as f32, WINDOW.1 as f32);
    const NARROW: (f32, f32) = (820., 620.);

    /// The images in docs/node-graph.
    #[test]
    fn screens() {
        let mut s = Stage::new(WIDE, 100);
        s.shot("screen");
        s.click(Role::Button, "Add a node");
        s.shot("add");
        s.key(Key::Escape);
        s.click(Role::Button, "Delete node");
        s.shot("delete");
        s.key(Key::Escape);
        for _ in 0..4 {
            s.click(Role::Button, "Zoom out");
        }
        s.shot("overview");
        Stage::new(WIDE, 200).shot("scaled");
        let mut s = Stage::new(NARROW, 100);
        s.shot("narrow");
        s.click(Role::Link, "Contact sheet");
        s.shot("empty");
    }

    #[test]
    fn a_drag_between_ports_connects_only_what_fits() {
        let mut s = Stage::new(WIDE, 100);
        let before = s.graph().clone();
        let (image, mask) = (s.port(1, PortDirection::Out, 0), s.port(3, PortDirection::In, 1));
        s.press(&[image, (600., 500.), mask]);
        assert_eq!(s.app.port_state(3, PortDirection::In, 1), PortVisualState::Incompatible);
        assert_eq!(s.app.port_state(4, PortDirection::In, 0), PortVisualState::Compatible);
        s.shot("connecting");
        s.release();
        assert_eq!(s.graph(), &before, "an image does not go into a mask");
        // Its own output would come back to it.
        s.drag(&[s.port(3, PortDirection::Out, 0), (700., 600.), s.port(3, PortDirection::In, 0)]);
        assert_eq!(s.graph(), &before);
        // From the input to the output works as well, and replaces what the input had.
        s.drag(&[s.port(4, PortDirection::In, 0), (700., 600.), image]);
        let link = Link { from: (1, 0), to: (4, 0) };
        assert!(s.graph().links.contains(&link) && s.graph().links.len() == 3);
        assert_eq!(s.app.selection, Selection::Link(link));
        s.key(Key::Escape);
        s.click(Role::Button, "Undo");
        assert_eq!(s.graph(), &before);
        s.press(&[image, (600., 500.)]);
        s.key(Key::Escape);
        assert_eq!(s.app.drag, None);
        s.release();
        assert_eq!(s.graph(), &before);
    }

    #[test]
    fn a_card_moves_after_a_real_drag_and_escape_puts_it_back() {
        let mut s = Stage::new(WIDE, 100);
        let (from, start) = (s.header(1), s.graph().node(1).unwrap().at);
        s.drag(&[from, (from.0 + 2., from.1 + 2.)]);
        assert_eq!((s.graph().node(1).unwrap().at, s.app.selection), (start, Selection::Node(1)));
        assert!(s.node(Role::Button, "Undo").is_disabled(), "a click leaves nothing to undo");
        s.press(&[from, (from.0 + 30., from.1 + 50.)]);
        assert_eq!(s.graph().node(1).unwrap().at, (start.0 + 30., start.1 + 50.));
        s.key(Key::Escape);
        s.release();
        assert_eq!(s.graph().node(1).unwrap().at, start);
        s.drag(&[from, (from.0 + 30., from.1 + 50.)]);
        s.click(Role::Button, "Undo");
        assert_eq!(s.graph(), &Graph::sample());
    }

    #[test]
    fn the_edge_of_a_card_changes_its_width_and_its_wires_follow() {
        let mut s = Stage::new(WIDE, 100);
        let edge = s.at((392. + CARD_WIDTH, 144. + 20.));
        s.drag(&[edge, (edge.0 + 40., edge.1)]);
        assert_eq!(s.graph().node(3).unwrap().width, CARD_WIDTH + 40.);
        assert_eq!(s.port(3, PortDirection::Out, 0).0, edge.0 + 40.);
        s.click(Role::Button, "Undo");
        assert_eq!(s.graph(), &Graph::sample());
        s.press(&[edge, (edge.0 + 40., edge.1)]);
        s.key(Key::Escape);
        s.release();
        assert_eq!(s.graph(), &Graph::sample());
        s.drag(&[edge, (edge.0 - 200., edge.1)]);
        assert_eq!(s.graph(), &Graph::sample(), "no narrower than its text needs");
    }

    #[test]
    fn a_node_is_found_and_added_from_the_keyboard() {
        let mut s = Stage::new(WIDE, 100);
        s.click(Role::Button, "Add a node");
        s.ctx.input.text.push_str("trim");
        s.frames();
        s.key(Key::Enter);
        assert!(!s.ctx.accessibility().nodes.iter().any(|(_, n)| n.role() == Role::Dialog));
        let added = s.graph().nodes.last().unwrap().clone();
        assert_eq!((added.name.as_str(), s.app.selection), ("Crop", Selection::Node(added.id)));
        assert_eq!((s.graph().nodes.len(), s.focused().as_str()), (5, "Add a node"));
        // There is one file to write, and the list says why a second is refused.
        s.click(Role::Button, "Add a node");
        s.ctx.input.text.push_str("save");
        s.frames();
        s.key(Key::Enter);
        assert_eq!(s.graph().nodes.len(), 5);
        s.key(Key::Escape);
        s.key(Key::Escape);
        s.click(Role::Button, "Add a node");
        s.ctx.input.text.push_str("crop");
        s.frames();
        s.key(Key::Enter);
        assert_eq!(s.graph().nodes.last().unwrap().name, "Crop 2");
    }

    #[test]
    fn deleting_a_connected_node_asks_first_and_can_be_undone() {
        let mut s = Stage::new(WIDE, 100);
        s.click(Role::Button, "Delete node");
        s.key(Key::Escape);
        assert_eq!((s.graph(), s.app.confirm), (&Graph::sample(), None));
        s.click(Role::Button, "Delete node");
        // Enter right away answers with the safe choice.
        s.key(Key::Enter);
        assert_eq!(s.graph(), &Graph::sample());
        s.click(Role::Button, "Delete node");
        let mut delete =
            s.ctx.accessibility().nodes.into_iter().map(|(_, n)| n).filter(|n| n.label() == Some("Delete"));
        let r = delete.next_back().unwrap().bounds().unwrap();
        let at = ((r.x0 + r.x1) as f32 / 2., (r.y0 + r.y1) as f32 / 2.);
        s.click_at(at);
        s.click_at(at);
        assert_eq!((s.graph().nodes.len(), s.graph().links.len()), (3, 0));
        s.click(Role::Button, "Undo");
        assert_eq!(s.graph(), &Graph::sample());
    }

    #[test]
    fn the_keyboard_reaches_a_card_moves_it_and_connects_it() {
        let mut s = Stage::new(WIDE, 100);
        (0..40).find(|_| {
            s.key(Key::Tab);
            s.focused() == "Export"
        });
        assert_eq!(s.focused(), "Export");
        s.key(Key::Down);
        assert_eq!(s.graph().node(4).unwrap().at, (752., 96.));
        s.key(Key::Enter);
        assert_eq!(s.app.selection, Selection::Node(4));
        let (x, y) = s.center(Role::ComboBox, "Image input");
        assert!(x > s.app.area.x + s.app.area.w && y > 0., "in the details");
        s.click(Role::ComboBox, "Image input");
        (0..5).find(|_| {
            s.key(Key::Up);
            s.focused() == "Not connected"
        });
        s.key(Key::Enter);
        assert!(!s.graph().links.iter().any(|link| link.to.0 == 4));
        assert_eq!(s.node(Role::Group, "Export").description(), Some("Connect an image"));
        assert!(s.node(Role::Button, "Run").is_disabled(), "nothing would reach the file");
    }

    #[test]
    fn a_card_and_the_details_show_the_same_setting() {
        let mut s = Stage::new(WIDE, 100);
        let first = s.center(Role::SpinButton, "Exposure");
        s.click_at((first.0 + 62., first.1));
        let Number { value, .. } = s.graph().node(3).unwrap().settings[0] else { panic!() };
        assert!((value - 0.4).abs() < 1e-4, "{value}");
        let nodes = s.ctx.accessibility().nodes.into_iter().map(|(_, n)| n);
        let shown: Vec<_> = nodes.filter(|n| n.label() == Some("Exposure")).filter_map(|n| n.numeric_value()).collect();
        assert!(shown.len() == 2 && shown.iter().all(|v| (v - 0.4).abs() < 1e-4), "{shown:?}");
        // An emptied field keeps the last number.
        s.click_at(first);
        s.key(Key::SelectAll);
        s.key(Key::Backspace);
        s.key(Key::Tab);
        let Number { value, .. } = s.graph().node(3).unwrap().settings[0] else { panic!() };
        assert!((value - 0.4).abs() < 1e-4, "{value}");
    }

    #[test]
    fn a_second_press_of_run_does_not_stop_the_run() {
        let mut s = Stage::new(WIDE, 100);
        let run = s.center(Role::Button, "Run");
        s.click_at(run);
        s.click_at(run);
        assert!(s.app.flow().running.is_some() && s.node(Role::Button, "Run").is_disabled());
        assert_eq!(s.center(Role::Button, "Run"), run, "Run stays where it was");
        s.shot("running");
        s.click(Role::Button, "Stop");
        assert!(s.app.flow().running.is_none() && !s.app.flow().finished);
        s.click_at(run);
        for _ in 0..5 {
            s.wait(900);
        }
        assert!(s.app.flow().running.is_none() && s.app.flow().finished);
        s.click(Role::Button, "Increase");
        assert!(!s.app.flow().finished, "the result no longer matches the graph");
    }

    #[test]
    fn every_size_keeps_the_controls_in_the_window() {
        for (size, scale) in [(WIDE, 100), (WIDE, 200), (NARROW, 100), ((640., 480.), 100), (WIDE, 50)] {
            let s = Stage::new(size, scale);
            for (role, label) in [
                (Role::Button, "Add a node"),
                (Role::Button, "Zoom in"),
                (Role::Button, "Curved connections"),
                (Role::Button, "Close details"),
                (Role::Button, "Delete node"),
                (Role::Button, "Run"),
            ] {
                let r = s.node(role, label).bounds().unwrap();
                let inside = r.x0 >= 0. && r.y0 >= 0. && r.x1 <= f64::from(size.0) && r.y1 <= f64::from(size.1);
                assert!(inside, "{label} at {size:?} {scale}%: {r:?}");
            }
        }
    }
}
