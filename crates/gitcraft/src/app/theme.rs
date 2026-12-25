//! GitCraft's colours, text sizes and widget look, with the same values GitCraft has
//! always used for its five themes: follow the system, dark, light, and the two high-contrast ones.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Vec2};
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// A theme choice, stored in the preferences by these ids.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    System,
    Dark,
    Light,
    DarkHc,
    LightHc,
}

impl Theme {
    pub const ALL: [Theme; 5] = [Theme::System, Theme::Dark, Theme::Light, Theme::DarkHc, Theme::LightHc];

    pub fn id(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Dark => "dark",
            Theme::Light => "light",
            Theme::DarkHc => "dark-hc",
            Theme::LightHc => "light-hc",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Theme::System => tr!("app-follow-system"),
            Theme::Dark => tr!("app-dark"),
            Theme::Light => tr!("app-light"),
            Theme::DarkHc => tr!("app-dark-high-contrast"),
            Theme::LightHc => tr!("app-light-high-contrast"),
        }
    }

    pub fn from_id(id: &str) -> Theme {
        Theme::ALL.into_iter().find(|t| t.id() == id).unwrap_or(Theme::System)
    }


    /// The theme in use for this choice: never `System`.
    fn resolve(self, ctx: &egui::Context) -> Theme {
        match self {
            Theme::System => match desktop_theme(ctx).or_else(|| ctx.system_theme()) {
                Some(egui::Theme::Light) => Theme::Light,
                _ => Theme::Dark,
            },
            t => t,
        }
    }
}

/// Every colour the interface draws with, for one theme. Names follow the theme tokens GitCraft has always used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub app: Color32,
    pub panel: Color32,
    pub panel2: Color32,
    pub toolbar: Color32,
    pub tabs: Color32,
    pub field: Color32,
    pub titlebar: Color32,
    pub menubar: Color32,
    pub line: Color32,
    pub line2: Color32,
    pub link: Color32,
    pub fg: Color32,
    pub fg2: Color32,
    pub fg3: Color32,
    pub selrow: Color32,
    pub hoverrow: Color32,
    pub menu_bg: Color32,
    /// What "white" means in this theme: white on dark themes, near-black on light ones, so
    /// light strokes and fills on dark panels turn into dark ones on light panels.
    ink: Color32,
    /// The opposite of `ink`, for edges and shadows.
    shade: Color32,
}

/// The accent for strokes, focus rings, selections and small marks: bright enough to see on every panel.
pub const ACCENT: Color32 = Color32::from_rgb(0x4d, 0x88, 0xff);
/// The accent as a solid fill under white text (primary buttons, checked boxes), at least 4.5:1 against white.
pub const ACCENT_FILL: Color32 = Color32::from_rgb(0x1f, 0x6f, 0xeb);
/// `ACCENT_FILL` under the pointer.
pub const ACCENT_FILL_HOVER: Color32 = Color32::from_rgb(0x19, 0x62, 0xd6);
/// Success, added lines and the commit action.
pub const GOOD: Color32 = Color32::from_rgb(0x5c, 0xb8, 0x5c);
/// Danger, errors and removals.
pub const BAD: Color32 = Color32::from_rgb(0xd9, 0x41, 0x3d);
/// Warnings and modified files.
pub const WARN: Color32 = Color32::from_rgb(0xde, 0x9b, 0x43);
/// AI actions.
pub const AI: Color32 = Color32::from_rgb(0x7b, 0x00, 0xff);
/// Merged pull requests, as the hosting services show them.
pub const MERGED: Color32 = Color32::from_rgb(0x8f, 0x6f, 0xe0);
/// `MERGED` darkened for text on a pale tint in light themes, as `ACCENT_FILL` is for the accent.
pub const MERGED_INK: Color32 = Color32::from_rgb(0x6e, 0x4c, 0xc4);
/// Search hits, in the graph and in the diff minimap.
pub const MATCH: Color32 = Color32::from_rgb(0xf2, 0xca, 0x33);
/// The dimmed window behind a dialog or the command palette.
pub const SCRIM: Color32 = Color32::from_black_alpha(128);
/// The close button of a custom title bar under the pointer, red as on Windows.
pub const CLOSE_HOVER: Color32 = Color32::from_rgb(196, 43, 28);

/// Text sizes. See docs/DESIGN_LANGUAGE.md: every text in the interface takes one of these, so that
/// the same role reads the same in every panel.
pub mod text {
    /// Badges, tags and counts squeezed into a dense row.
    pub const MICRO: f32 = 10.5;
    /// Help under a control, captions, timestamps and other meta; group captions in semibold.
    pub const CAPTION: f32 = 11.5;
    /// Secondary text, links, compact controls and their fields, and checkbox labels outside forms.
    pub const SMALL: f32 = 12.0;
    /// Rows of dense data lists: the graph, history, file and repository lists.
    pub const ROW: f32 = 12.5;
    /// Body text, menu items, tabs, buttons and fields.
    pub const BODY: f32 = 13.0;
    /// Dialog, card and detail titles, in semibold.
    pub const TITLE: f32 = 14.0;
    /// Page titles, in semibold.
    pub const PAGE: f32 = 18.0;
    /// Code, diffs, paths that need columns and SHAs.
    pub const CODE: f32 = 12.0;
    /// Monospace inside meta lines: short SHAs, shortcut chips, line numbers, hunk headers.
    pub const CODE_SM: f32 = 11.0;
}

/// Corner radii. See docs/DESIGN_LANGUAGE.md: one radius per kind of element, larger for larger surfaces.
pub mod radius {
    /// Marks inside a row: file status marks, counters, progress bars.
    pub const XS: u8 = 3;
    /// Small parts of a control: checkboxes, chips, branch labels, the thumb of a segmented control.
    pub const SM: u8 = 4;
    /// Controls: buttons, fields, combo boxes, segmented controls, tooltips, selected rows.
    pub const MD: u8 = 6;
    /// Raised surfaces: menus, pop-ups, cards.
    pub const LG: u8 = 8;
    /// Dialogs and other window-sized surfaces.
    pub const XL: u8 = 10;

    /// Fully rounded ends for something `height` tall: grips, accent bars, badges and pills.
    pub fn pill(height: f32) -> u8 {
        (height / 2.0).round().clamp(0.0, 255.0) as u8
    }
}

/// Control heights and other fixed sizes. See docs/DESIGN_LANGUAGE.md.
pub mod size {
    /// Actions inside a list row or a hunk header, where a compact control would not fit.
    pub const CONTROL_XS: f32 = 20.0;
    /// Compact controls: panel headers, toolbars inside a pane, search fields over lists.
    pub const CONTROL_SM: f32 = 24.0;
    /// Standard controls: forms, preferences, dialogs.
    pub const CONTROL: f32 = 28.0;
    /// Prominent controls: the main action at the bottom of a panel or dialog.
    pub const CONTROL_LG: f32 = 32.0;
    /// The box of a checkbox.
    pub const CHECK: f32 = 16.0;
    /// Icons beside text.
    pub const ICON: f32 = 14.0;
    /// A row of a list or tree: files, branches, remotes.
    pub const ROW: f32 = 24.0;
    /// A panel header or a toolbar inside a pane.
    pub const BAR: f32 = 30.0;
    /// A row of a navigation sidebar, such as the preference sections.
    pub const NAV_ROW: f32 = 32.0;
}

/// Spacing on a 4 px grid. See docs/DESIGN_LANGUAGE.md.
pub mod space {
    /// Between an icon and its label, or inside a tight group.
    pub const XS: f32 = 4.0;
    /// Between a control and its label, and between controls in a row.
    pub const SM: f32 = 8.0;
    /// Inside cards and pop-ups.
    pub const MD: f32 = 12.0;
    /// Between groups, and around dialog content.
    pub const LG: f32 = 16.0;
    /// Between sections of a page.
    pub const XL: f32 = 24.0;
    /// The padding inside a badge or chip: the one step off the grid, so that small text sits
    /// centred in a 16 px pill.
    pub const CHIP: egui::Vec2 = egui::vec2(6.0, 2.0);
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// `rgb` at `alpha` (0 to 1).
fn alpha(rgb: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb.r(), rgb.g(), rgb.b(), (a * 255.0).round() as u8)
}

impl Palette {
    pub fn of(theme: Theme) -> Palette {
        let white = Color32::WHITE;
        let black = Color32::BLACK;
        let accent_row = |a| alpha(ACCENT, a);
        let dark = Palette {
            dark: true,
            // Neutral layers, darkest at the back: app canvas, then panels, then raised surfaces.
            app: hex(0x1c1c1f),
            panel: hex(0x242428),
            panel2: hex(0x2b2b30),
            toolbar: hex(0x2a2a2f),
            tabs: hex(0x202023),
            field: hex(0x19191c),
            titlebar: hex(0x18181b),
            menubar: hex(0x18181b),
            line: alpha(white, 0.08),
            line2: alpha(white, 0.14),
            link: hex(0x40c5ec),
            fg: alpha(white, 0.87),
            fg2: alpha(white, 0.62),
            fg3: alpha(white, 0.42),
            selrow: accent_row(0.2),
            hoverrow: accent_row(0.1),
            menu_bg: hex(0x2c2c31),
            ink: white,
            shade: black,
        };
        let light = Palette {
            dark: false,
            app: hex(0xfafafa),
            panel: hex(0xf3f3f3),
            panel2: hex(0xebebeb),
            toolbar: hex(0xf7f7f7),
            tabs: hex(0xebebeb),
            field: hex(0xffffff),
            titlebar: hex(0xe9e9e9),
            menubar: hex(0xf0f0f0),
            line: hex(0xd6d6d6),
            line2: hex(0xbdbdbd),
            link: hex(0x005c95),
            fg: alpha(black, 0.8),
            fg2: alpha(black, 0.6),
            fg3: alpha(black, 0.42),
            selrow: Color32::from_rgba_unmultiplied(0x5f, 0x8e, 0xed, 0x33),
            hoverrow: Color32::from_rgba_unmultiplied(0x5f, 0x8e, 0xed, 0x19),
            menu_bg: hex(0xffffff),
            ink: hex(0x111214),
            shade: white,
        };
        match theme {
            Theme::Dark | Theme::System => dark,
            Theme::Light => light,
            Theme::LightHc => Palette {
                fg: Color32::from_rgba_unmultiplied(0, 0, 0, 0xe5),
                fg2: Color32::from_rgba_unmultiplied(0, 0, 0, 0xb3),
                fg3: Color32::from_rgba_unmultiplied(0, 0, 0, 0x99),
                line: hex(0x8a8a8a),
                ..light
            },
            Theme::DarkHc => Palette {
                app: hex(0x090a0b),
                panel: hex(0x141618),
                panel2: hex(0x1d2023),
                toolbar: hex(0x191c20),
                tabs: hex(0x111316),
                field: hex(0x000000),
                titlebar: hex(0x000000),
                menubar: hex(0x050505),
                line: alpha(white, 0.25),
                fg: alpha(white, 0.9),
                fg2: alpha(white, 0.75),
                fg3: alpha(white, 0.55),
                hoverrow: accent_row(0.15),
                menu_bg: hex(0x15171a),
                ..dark
            },
        }
    }

    /// The theme's "white" at `a`: `text-white/80`, `bg-white/10` and the like.
    pub fn white(&self, a: f32) -> Color32 {
        alpha(self.ink, a)
    }

    /// The theme's "black" at `a`: `border-black/30` and the like.
    pub fn black(&self, a: f32) -> Color32 {
        alpha(self.shade, a)
    }
}

static CURRENT: RwLock<Option<Palette>> = RwLock::new(None);
static CHOICE: RwLock<Theme> = RwLock::new(Theme::System);
static FOLLOW: AtomicBool = AtomicBool::new(true);

/// The colours in use.
pub fn p() -> Palette {
    CURRENT.read().ok().and_then(|p| *p).unwrap_or_else(|| Palette::of(Theme::Dark))
}

/// Use `choice` from now on, and look it up again whenever the system changes when it is
/// [`Theme::System`] (see [`follow_system`]).
pub fn choose(choice: Theme, ctx: &egui::Context) {
    FOLLOW.store(choice == Theme::System, Ordering::Relaxed);
    if let Ok(mut c) = CHOICE.write() {
        *c = choice;
    }
    install(super::vs_themes::palette(Palette::of(choice.resolve(ctx))), ctx);
}

pub(super) fn refresh(ctx: &egui::Context) {
    let choice = CHOICE.read().map(|value| *value).unwrap_or(Theme::System);
    choose(choice, ctx);
}

/// Once per frame: when following the system, switch with it.
pub fn follow_system(ctx: &egui::Context) {
    if FOLLOW.load(Ordering::Relaxed) {
        let now = super::vs_themes::palette(Palette::of(Theme::System.resolve(ctx)));
        if now != p() {
            install(now, ctx);
        }
    }
}

fn install(palette: Palette, ctx: &egui::Context) {
    if let Ok(mut c) = CURRENT.write() {
        *c = Some(palette);
    }
    apply_style(ctx);
}

type Watched = Option<(craft_platform::appearance::Watcher, std::sync::Arc<std::sync::OnceLock<egui::Context>>)>;

thread_local! {
    static WATCHED: std::cell::OnceCell<Watched> = const { std::cell::OnceCell::new() };
    /// Whether the first answer was waited for.
    static WAITED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Ask the desktop for its dark or light setting before the window opens, on the thread that
/// draws it, so the answer arrives while the window is created rather than holding up the
/// first frame.
pub fn prestart() {
    WATCHED.with(|w| {
        w.get_or_init(start_watcher);
    });
}

fn start_watcher() -> Watched {
    use std::sync::{Arc, OnceLock};
    let wake = Arc::new(OnceLock::<egui::Context>::new());
    let target = Arc::clone(&wake);
    let watcher = craft_platform::appearance::Watcher::start(move || {
        if let Some(ctx) = target.get() {
            ctx.request_repaint();
        }
    })?;
    Some((watcher, wake))
}

/// The desktop's dark or light setting, watched through the XDG Settings portal so a change shows
/// at once. `None` where there is no portal (macOS and Windows, where the window library tells).
fn desktop_theme(ctx: &egui::Context) -> Option<egui::Theme> {
    use craft_platform::appearance::{Theme as Desktop, sync_native_window_theme};
    WATCHED.with(|w| {
        let (watcher, wake) = w.get_or_init(start_watcher).as_ref()?;
        // So the first frame already has the desktop's look (the answer is usually in by now).
        if !WAITED.replace(true) {
            watcher.wait_first(std::time::Duration::from_millis(250));
        }
        let _ = wake.set(ctx.clone());
        let observed = watcher.current();
        sync_native_window_theme(ctx, observed);
        observed.map(|t| match t {
            Desktop::Dark => egui::Theme::Dark,
            Desktop::Light => egui::Theme::Light,
        })
    })
}

/// Text fields get a border in the light themes, where the field is as white as its panel.
struct FieldBorder;

impl egui::theme::StyleProvider<egui::widget_style::TextEditStyle> for FieldBorder {
    fn style(&mut self, args: &egui::widget_style::StyleArgs<'_>) -> egui::widget_style::TextEditStyle {
        use egui::theme::StyleProvider;
        let mut style: egui::widget_style::TextEditStyle = StyleProvider::style(&mut egui::theme::DefaultStyle, args);
        let frame = &mut style.atom_layout.frame;
        if frame.stroke.width == 0.0 {
            *frame = frame.apply_stroke_and_expansion_without_layout_shift(Stroke::new(1.0, p().white(0.1)), 0.0);
        }
        style
    }
}

/// The height of a row in a menu, a context menu or a combo box list.
pub const MENU_ROW: f32 = 26.0;

/// Rows in menus, context menus and combo box lists: rounded, borderless highlights with room on both
/// sides, a neutral fill under the pointer and a soft accent tint on the current choice, as macOS and
/// Windows 11 draw them. Buttons anywhere else keep egui's look.
struct MenuRows;

impl egui::theme::StyleProvider<egui::widget_style::ButtonStyle> for MenuRows {
    fn style(&mut self, args: &egui::widget_style::StyleArgs<'_>) -> egui::widget_style::ButtonStyle {
        use egui::theme::StyleProvider;
        use egui::class::HasClasses as _;
        use egui::widget_style::{TextVisuals, WidgetState};
        let mut style: egui::widget_style::ButtonStyle = StyleProvider::style(&mut egui::theme::DefaultStyle, args);
        // A combo box placed in a pop-up, such as the notification filter, stays a combo box, open or
        // closed: styling it as a menu row made it look unlike the others and shift when opened.
        // The rows of its list are not combo buttons and still get the menu-row look.
        if !in_menu(args.stack) || args.classes.has_class(&egui::ComboBox::CLASS) {
            return style;
        }
        let c = p();
        let selected = args.classes.has_class(&egui::Button::CLASS_SELECTED);
        let fill = match (args.state, selected) {
            (WidgetState::Hovered, true) => alpha(ACCENT, 0.3),
            (_, true) => alpha(ACCENT, 0.2),
            (WidgetState::Hovered, false) => c.white(0.09),
            (WidgetState::Active, false) => c.white(0.06),
            _ => Color32::TRANSPARENT,
        };
        let ink = if selected || args.state == WidgetState::Hovered { c.white(1.0) } else { c.fg };
        let layout = &mut style.atom_layout;
        layout.frame = egui::Frame::new().fill(fill).corner_radius(CornerRadius::same(radius::SM)).inner_margin(egui::Margin::symmetric(8, 0));
        layout.min_size.y = layout.min_size.y.max(MENU_ROW);
        layout.text_style = TextVisuals::new(args.style, TextStyle::Body, ink);
        layout.image_tint = Color32::WHITE;
        style
    }
}

/// Whether a widget is in a pop-up menu rather than on a menu bar, as `egui::menu::is_in_menu` decides.
/// A menu bar is the one horizontal menu.
fn in_menu(stack: &egui::UiStack) -> bool {
    for frame in stack.iter() {
        let tagged = frame.info.tags.contains(egui::containers::menu::MenuConfig::MENU_CONFIG_TAG);
        if tagged || matches!(frame.kind(), Some(egui::UiKind::Popup | egui::UiKind::Menu)) {
            return !(tagged && frame.layout_direction.is_horizontal());
        }
    }
    false
}

pub fn apply_style(ctx: &egui::Context) {
    ctx.add_widget_theme::<egui::widget_style::TextEditStyle>(FieldBorder);
    ctx.add_widget_theme::<egui::widget_style::ButtonStyle>(MenuRows);
    let c = p();
    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(text::TITLE, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(text::BODY, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(text::BODY, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(text::CAPTION, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(text::CODE, FontFamily::Monospace)),
    ]
    .into();
    let s = &mut style.spacing;
    s.item_spacing = Vec2::new(space::SM, 4.0);
    s.button_padding = Vec2::new(10.0, 4.0);
    // egui's own widgets stay 22 px so dense panels keep their rows; forms and toolbars that mix egui
    // widgets with GitCraft's raise this to `size::CONTROL` or `size::CONTROL_SM` (DESIGN_LANGUAGE.md).
    s.interact_size = Vec2::new(40.0, 22.0);
    s.icon_width = size::CHECK;
    s.icon_width_inner = 10.0;
    s.icon_spacing = space::SM;
    s.scroll.bar_width = 7.0;
    s.scroll.floating = true;
    // Menus: 6 px around the items, as craft-menu lays them out by default. This and the badge
    // padding are the documented steps off the 4 px grid (DESIGN_LANGUAGE.md, Exceptions).
    s.menu_margin = 6.into();
    s.window_margin = (space::LG as i8).into();

    let mut v = if c.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.dark_mode = c.dark;
    v.panel_fill = c.app;
    // Menus, combo lists and pop-ups float on the raised menu surface.
    v.window_fill = c.menu_bg;
    v.extreme_bg_color = c.field;
    v.faint_bg_color = c.panel2;
    v.code_bg_color = c.field;
    v.override_text_color = Some(c.fg);
    v.weak_text_color = Some(c.fg2);
    v.hyperlink_color = c.link;
    v.window_stroke = Stroke::new(1.0, c.line2);
    v.window_corner_radius = CornerRadius::same(radius::XL);
    v.menu_corner_radius = CornerRadius::same(radius::LG);
    v.selection.bg_fill = super::vs_themes::selection().unwrap_or_else(|| alpha(ACCENT, 0.4));
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.text_cursor.stroke = Stroke::new(1.5, c.fg);
    // Raised surfaces cast one soft shadow: lighter in the light themes, where it reads against white.
    let shadow = Color32::from_black_alpha(if c.dark { 110 } else { 40 });
    v.popup_shadow = egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: shadow };
    v.window_shadow = egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: shadow };
    let round = CornerRadius::same(radius::MD);
    // Controls have a faint edge so they read as controls on every panel, as on macOS and Windows 11.
    let edge = Stroke::new(1.0, c.white(0.1));
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = c.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, c.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0, c.fg);
    w.noninteractive.corner_radius = round;
    w.inactive.bg_fill = c.white(0.08);
    w.inactive.weak_bg_fill = c.white(0.05);
    w.inactive.bg_stroke = edge;
    w.inactive.fg_stroke = Stroke::new(1.0, c.fg);
    w.inactive.corner_radius = round;
    w.hovered.bg_fill = c.white(0.13);
    w.hovered.weak_bg_fill = c.white(0.09);
    w.hovered.bg_stroke = Stroke::new(1.0, c.white(0.16));
    w.hovered.fg_stroke = Stroke::new(1.0, c.white(1.0));
    w.hovered.corner_radius = round;
    w.hovered.expansion = 0.0;
    // Pressed steps back below hovered, as the shared components do.
    w.active.bg_fill = c.white(0.06);
    w.active.weak_bg_fill = c.white(0.06);
    w.active.bg_stroke = Stroke::new(1.0, c.white(0.16));
    w.active.fg_stroke = Stroke::new(1.0, c.white(1.0));
    w.active.corner_radius = round;
    w.active.expansion = 0.0;
    w.open.bg_fill = c.white(0.1);
    w.open.weak_bg_fill = c.white(0.1);
    w.open.bg_stroke = Stroke::new(1.0, alpha(ACCENT, 0.6));
    w.open.corner_radius = round;
    style.visuals = v;
    // Follow GitCraft's choice rather than egui's guess, so pop-ups use the same colours.
    ctx.options_mut(|o| {
        o.theme_preference = if c.dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light };
    });
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
    // The system's own title bar and dialogs follow the same choice. When following the system,
    // leave them alone, or the window would stop reporting the system's changes.
    let system = if FOLLOW.load(Ordering::Relaxed) {
        egui::SystemTheme::SystemDefault
    } else if c.dark {
        egui::SystemTheme::Dark
    } else {
        egui::SystemTheme::Light
    };
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(system));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG contrast ratio of `fg` drawn over `bg`.
    fn contrast(fg: Color32, bg: Color32) -> f32 {
        let [r, g, b, a] = fg.to_srgba_unmultiplied();
        let a = a as f32 / 255.0;
        let over = |c: u8, under: u8| (c as f32 * a + under as f32 * (1.0 - a)) / 255.0;
        let blended = [over(r, bg.r()), over(g, bg.g()), over(b, bg.b())];
        let lum = |c: [f32; 3]| {
            let lin = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
        };
        let b = [bg.r() as f32 / 255.0, bg.g() as f32 / 255.0, bg.b() as f32 / 255.0];
        let (l1, l2) = (lum(blended), lum(b));
        (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
    }

    #[test]
    fn every_theme_keeps_text_readable_on_its_panels() {
        for theme in Theme::ALL {
            let c = Palette::of(theme);
            for bg in [c.app, c.panel, c.toolbar, c.tabs, c.menubar] {
                assert!(contrast(c.fg, bg) >= 7.0, "{theme:?}: body text {:.1}", contrast(c.fg, bg));
                assert!(contrast(c.fg2, bg) >= 4.5, "{theme:?}: secondary text {:.1}", contrast(c.fg2, bg));
            }
        }
    }

    #[test]
    fn white_text_is_readable_on_the_accent_fill() {
        for fill in [ACCENT_FILL, ACCENT_FILL_HOVER] {
            assert!(contrast(Color32::WHITE, fill) >= 4.5, "{fill:?}: {:.1}", contrast(Color32::WHITE, fill));
        }
    }

    #[test]
    fn theme_ids_round_trip_and_unknown_ids_follow_the_system() {
        for theme in Theme::ALL {
            assert_eq!(Theme::from_id(theme.id()), theme);
        }
        assert_eq!(Theme::from_id("solarized"), Theme::System);
    }

    /// A combo box inside a pop-up keeps its own look: the button padding around its text, a height
    /// under a menu row's, and opening it doesn't move or resize it.
    #[test]
    fn a_combo_box_in_a_pop_up_stays_put_when_opened() {
        let ctx = egui::Context::default();
        super::apply_style(&ctx);
        let mut choice = 0;
        // The combo box's rectangle and where its selected text starts. The first frame sizes the
        // pop-up without painting it.
        let mut frame = |events: Vec<egui::Event>| -> (egui::Rect, Option<f32>) {
            let mut rect = None;
            let mut output = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                egui::Popup::new(egui::Id::NULL.with("test_popup"), ui.ctx().clone(), egui::pos2(20.0, 20.0), egui::LayerId::new(egui::Order::Foreground, egui::Id::NULL.with("test_layer")))
                    // Styled as the bell's menu is (`Popup::menu`).
                    .kind(egui::PopupKind::Menu)
                    .style(egui::containers::menu::menu_style)
                    .open(true)
                    .show(|ui| {
                        crate::app::widgets::control_style_in_popup(ui);
                        let response = crate::app::widgets::combo("test_combo").selected_text("All").show_ui(ui, |ui| {
                            for (i, label) in ["All", "Read", "Unread"].into_iter().enumerate() {
                                ui.selectable_value(&mut choice, i, label);
                            }
                        }).response;
                        rect = Some(response.rect);
                    });
            });
            output.textures_delta.clear();
            let rect = rect.expect("the combo box was drawn");
            let text = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == "All" && rect.contains(t.pos + egui::vec2(1.0, 1.0)) => Some(t.pos.x),
                _ => None,
            });
            (rect, text)
        };
        frame(vec![]);
        let (closed, text) = frame(vec![]);
        let text = text.expect("the selected text was painted");
        let padding = ctx.global_style().spacing.button_padding.x;
        assert!(text - closed.left() >= padding - 0.5, "the text is {} px from the edge", text - closed.left());
        assert!(closed.height() < super::MENU_ROW, "the combo box is {} px tall, like a menu row", closed.height());
        let at = closed.center();
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        frame(vec![egui::Event::PointerMoved(at), press(true)]);
        frame(vec![press(false)]);
        let (open, _) = frame(vec![]);
        assert_eq!(closed, open, "the combo box moved or resized when its list opened");
    }

    #[test]
    fn the_design_guide_lists_every_text_size() {
        let guide = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/DESIGN_LANGUAGE.md")).unwrap();
        let table = guide.split("### Type").nth(1).and_then(|rest| rest.split("\n### ").next()).unwrap();
        let mut sizes = std::collections::BTreeMap::new();
        for line in table.lines() {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            if let [_, name, size, ..] = cells.as_slice()
                && let (Some(name), Ok(size)) = (name.strip_prefix('`').and_then(|n| n.strip_suffix('`')), size.parse::<f32>())
            {
                sizes.insert(name.to_owned(), size);
            }
        }
        let tokens = [
            ("MICRO", text::MICRO),
            ("CAPTION", text::CAPTION),
            ("SMALL", text::SMALL),
            ("ROW", text::ROW),
            ("BODY", text::BODY),
            ("TITLE", text::TITLE),
            ("PAGE", text::PAGE),
            ("CODE", text::CODE),
            ("CODE_SM", text::CODE_SM),
        ];
        assert_eq!(sizes.len(), tokens.len(), "the guide's type table: {sizes:?}");
        for (name, size) in tokens {
            assert_eq!(sizes.get(name), Some(&size), "text::{name} in docs/DESIGN_LANGUAGE.md");
        }
    }

    /// Screens use the shared components and the type scale, so the guide's rules hold: no
    /// `on_hover_text` (use `.tip`), no `toggle_value` (use `widgets::toggle_chip`), no `ui.spinner`
    /// (the guide allows motion only for the activity indicator), and no literal font size outside the
    /// exceptions the guide lists.
    #[test]
    fn screens_follow_the_design_guide() {
        // The literal sizes the guide lists under Exceptions, by file.
        const EXCEPTIONS: [(&str, &str); 6] = [
            ("frame.rs", "13.5"),
            ("toolbar.rs", "15.0"),
            ("left.rs", "9.5"),
            ("graph.rs", "7.5"),
            ("widgets.rs", "10.0"),
            ("widgets.rs", "9.5"),
        ];
        fn walk(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, files);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src/app"));
        let mut files = Vec::new();
        walk(root, &mut files);
        let mut found = Vec::new();
        for path in files {
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            // The font module sizes the user's font preferences.
            if name == "fonts.rs" {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            // Tests may build whatever they need.
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            for (n, line) in code.lines().enumerate() {
                let line = line.split("//").next().unwrap_or_default();
                for banned in ["on_hover_text(", "toggle_value(", ".spinner("] {
                    if line.contains(banned) {
                        found.push(format!("{name}:{}: {banned}", n + 1));
                    }
                }
                for call in ["FontId::proportional(", "FontId::monospace(", "semibold(", "bold(", ".size("] {
                    for (at, _) in line.match_indices(call) {
                        // `semibold(` is checked on its own.
                        if call == "bold(" && line[..at].ends_with("semi") {
                            continue;
                        }
                        let arg: String = line[at + call.len()..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                        if !arg.is_empty() && !EXCEPTIONS.contains(&(name.as_str(), arg.as_str())) {
                            found.push(format!("{name}:{}: {call}{arg})", n + 1));
                        }
                    }
                }
            }
        }
        assert!(found.is_empty(), "use theme::text and the shared components (docs/DESIGN_LANGUAGE.md):\n{}", found.join("\n"));
    }
}
