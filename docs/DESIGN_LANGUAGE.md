# GitCraft design language

This guide describes how GitCraft's interface looks and how to build screens and components that match it. GitCraft draws its own interface with egui, so nothing comes from the operating system's toolkit. The aim is for GitCraft to feel at home next to current macOS and Windows 11 apps: calm neutral surfaces, one accent colour, soft rounded controls, clear focus, and content that lines up.

The tokens are in [theme.rs](../crates/gitcraft/src/app/theme.rs) and the shared components in [widgets.rs](../crates/gitcraft/src/app/widgets.rs) and [ctxmenu.rs](../crates/gitcraft/src/app/ctxmenu.rs). Use them instead of writing out numbers and painters again. If a screen needs something the components don't offer, extend the component and update this guide in the same change. Every value a screen shows comes either from a token or a shared component, or it is listed under [Exceptions](#exceptions).

## Principles

1. **Content first.** Repository data such as the graph, diffs and files is the subject. The chrome stays quiet: neutral surfaces, thin edges, and no decoration that doesn't tell the user something.
2. **One accent.** Blue marks what is selected or focused, and the main action. Green, red, amber and purple keep their meanings: success or added, danger or removed, modified or warning, and AI. Never use colour as the only signal; pair it with an icon, a mark or text.
3. **Everything lines up.** Controls in a row share a height and a centre line. A label is centred on the first line of the control it describes. Edges follow the 4 px grid.
4. **Same thing, same look.** A segmented control, a checkbox or a text field looks and behaves the same in every panel, dialog and preference page.
5. **Every theme, every language.** Check each change in the dark, light and high-contrast themes, and with long translations (`--language pseudo`). Text must never be cut without an ellipsis or overflow its control.

## Tokens

### Colour

Take colours from the palette, `theme::p()`; never write raw hex values in a screen. The palette is a set of layered neutral surfaces. In dark themes the back layer is the darkest; in light themes it is the lightest.

| Token | Use |
| --- | --- |
| `app` | The window canvas: the graph, editors and the preference page. |
| `panel`, `panel2` | Side panels, dialogs and cards on the canvas, and a second layer inside them, such as a dialog's sidebar. |
| `toolbar`, `tabs`, `titlebar`, `menubar` | The window chrome around the content. |
| `field` | The inside of text fields, text areas and unchecked checkboxes. |
| `menu_bg` | Menus, tooltips and the command palette, raised above panels. |
| `line`, `line2` | Separators, and edges that need to read more strongly. |
| `fg`, `fg2`, `fg3` | Body text; secondary text such as help and captions; placeholder and quiet meta text. |
| `selrow`, `hoverrow` | Selected and hovered rows. |
| `link` | Text that opens something: a web page, a file, a folder or another view. |

`p().white(a)` and `p().black(a)` are the theme's ink and shade at an opacity. Ink is white in dark themes and near-black in light ones, so `c.white(0.08)` is a faint fill in every theme. This also means **`c.white(1.0)` is not white in a light theme**: on a solid accent or colour fill, use `Color32::WHITE`.

An installed VS Code colour theme can replace the palette and the selection colour (`vs_themes::palette`, called from `theme::choose`). Screens never need to know: they read `p()` as usual. The contrast test checks only the built-in themes.

| Constant | Use |
| --- | --- |
| `ACCENT` | Focus rings, the edge of a focused field, selection outlines, ticks and small marks. |
| `ACCENT_FILL`, `ACCENT_FILL_HOVER` | Solid fills under white text: primary buttons, checked checkboxes, the selected command, notification counts. They keep at least 4.5:1 contrast with white, and a test checks it. |
| `GOOD`, `BAD`, `WARN`, `AI` | Status: success or added, danger or error, warning, AI. |
| `widgets::MODIFIED`, `widgets::REMOVED` | Modified files (the same as `WARN`) and removed lines or files: a softer red that reads as text. |
| `MERGED`, `MERGED_INK` | Merged pull requests, in the hosting services' purple; `MERGED_INK` is its darker text colour on a tint in light themes. |
| `MATCH` | Search hits, in the graph and the diff minimap. |
| `widgets::SELECTED_BRANCH`, `widgets::LANE_COLORS` | Graph lanes and the checked-out branch. |
| `SCRIM` | The dimmed window behind a dialog or the command palette. |
| `CLOSE_HOVER` | The red of the custom title bar's close button under the pointer, as on Windows. |

Status colours work as a tint (`gamma_multiply(0.15–0.3)`) with an edge or text in the full colour, not as large solid areas.

Contrast targets:
- Text must reach 4.5:1 against its background.
- Body text must reach 7:1 against the panels; `every_theme_keeps_text_readable_on_its_panels` checks the palette.
- Non-text marks such as edges and focus rings must reach 3:1.

### Type

GitCraft uses the bundled proportional and monospace fonts from [fonts.rs](../crates/gitcraft/src/app/fonts.rs). Every text size comes from `theme::text`; a test checks that this table matches it.

| Token | Size | Role |
| --- | --- | --- |
| `MICRO` | 10.5 | Badges (semibold), and counts squeezed into a dense row. |
| `CAPTION` | 11.5 | Help under a control, captions, timestamps and other meta. In semibold, it is the caption over a group of rows, a menu heading or a column header. Buttons at `CONTROL_XS`. |
| `SMALL` | 12 | Secondary text, links, compact controls and their fields, and buttons at `CONTROL_SM`. |
| `ROW` | 12.5 | Rows of dense data lists: the graph, history, file and repository lists. |
| `BODY` | 13 | Body text, menu items, tabs, form labels, buttons and fields at `CONTROL` and `CONTROL_LG`, section headers, checkbox labels in forms. |
| `TITLE` | 14 | Dialog, card and detail titles, in semibold. Buttons 40 px tall, on start screens. |
| `PAGE` | 18 | Page titles, such as a preference section, in semibold. |
| `CODE` | 12 | Monospace: code, diffs, paths that need columns, SHAs. |
| `CODE_SM` | 11 | Monospace inside meta lines: short SHAs, shortcut chips, line numbers, hunk headers. |

egui's text styles follow the same scale: `Heading` is `TITLE`, `Body` and `Button` are `BODY`, `Small` is `CAPTION`, and `Monospace` is `CODE`.

- Use monospace only for text that is code or Git data. Labels, statuses such as "Unstaged" and button text are proportional.
- Emphasise with weight (`fonts::semibold`, or `fonts::bold` for single letters and counts that must read at a small size) or colour, not with `RichText::strong` or with small size jumps. Both take a token from `theme::text`.
- Use sentence or title case as the English catalog already does. Don't upper-case text in code: translations decide their own case.

### Space

Use the `theme::space` steps, which are all on a 4 px grid:

| Token | Value | Use |
| --- | --- | --- |
| `XS` | 4 | Between an icon and its label, and inside tight groups. |
| `SM` | 8 | Between a control and its label, between controls in a row, and the side padding of fields and compact buttons. |
| `MD` | 12 | Inside cards and pop-ups, and the side padding of buttons at `CONTROL` or larger. |
| `LG` | 16 | Between groups, and around dialog content. |
| `XL` | 24 | Between sections of a page. |
| `CHIP` | 6 × 2 | The padding inside a badge or chip: the one step off the grid. |

### Radius

Each kind of element has one radius from `theme::radius`, and larger surfaces get larger radii, as in macOS and Windows 11:

| Token | Value | Use |
| --- | --- | --- |
| `XS` | 3 | Marks inside a row: file status marks, counters, progress bars. |
| `SM` | 4 | Parts of a control: checkboxes, chips, branch labels, the thumb of a segmented control, the hover of an icon button, menu-row highlights. |
| `MD` | 6 | Controls: buttons, fields, combo boxes, segmented tracks, tooltips, selected sidebar rows. |
| `LG` | 8 | Raised surfaces: menus, pop-ups, combo lists, cards, the command palette. |
| `XL` | 10 | Dialogs, the window frame and other window-sized surfaces. |
| `pill(h)` | h / 2 | Fully rounded ends: badges, grips, accent bars, notification counts. |

Full-width structural areas such as panels, toolbars and table rows stay square.

### Size

| Token | Value | Use |
| --- | --- | --- |
| `size::CONTROL_XS` | 20 | Actions inside a list row or a hunk header, where a compact control doesn't fit. |
| `size::CONTROL_SM` | 24 | Compact controls: panel headers, pane toolbars, search fields over lists. |
| `size::CONTROL` | 28 | Forms: preferences, dialogs, setup screens. |
| `size::CONTROL_LG` | 32 | The main action at the bottom of a panel or dialog, and the start screen's buttons. |
| `size::ROW` | 24 | A row of a list or tree: files, branches, remotes. |
| `size::BAR` | 30 | A panel header or a toolbar inside a pane. |
| `size::NAV_ROW` | 32 | A row of a navigation sidebar, such as the preference sections or the clone dialog's sources. |
| `MENU_ROW` | 26 | A row of a menu, a context menu or a combo list. |
| `size::CHECK` | 16 | A checkbox's box, and the tick column of menus. |
| `size::ICON` | 14 | Icons beside text, and icon buttons; 16 for icons that stand alone. Rows of the left sidebar and their header actions use 13, to sit inside a 24 px row. |

egui's own widgets (labels, combo boxes, sliders) keep a 22 px `interact_size.y` so that dense panels keep their rows. Where a row mixes them with GitCraft's controls, raise the height for that row with `ui.spacing_mut().interact_size.y = size::CONTROL_SM`, or `size::CONTROL` in a form as the preferences and dialogs do.

### Elevation

Surfaces are separated first by tone and a 1 px edge, and by a shadow only when they float:

- **Flat:** panels, toolbars and cards. A tone step from what is behind them, with an optional `line` edge and no shadow.
- **Raised:** menus, pop-ups and combo lists use `menu_bg`, a `line2` edge, an `LG` radius and `popup_shadow`. Tooltips (`widgets::tooltip_frame`) use the same surface with an `MD` radius and a smaller shadow.
- **Overlay:** dialogs. `window_shadow` and an `XL` radius, over the `SCRIM`.

Don't stack shadows or draw them inside panels.

## States

Every component paints these states the same way, and a custom one must match them. Ink opacities are `c.white(a)`:

| Kind | Rest | Hover | Pressed |
| --- | --- | --- | --- |
| Default button, toggle chip off | fill 0.07, edge 0.11 | fill 0.11, edge 0.16 | fill 0.05 |
| Primary button | `ACCENT_FILL` | `ACCENT_FILL_HOVER` | `ACCENT_FILL` |
| Success, Ai, Danger button | tint 0.18 (Danger 0.06), edge in the colour | tint 0.28 (Danger 0.16) | as hover |
| Toggle chip and icon toggle on | `ACCENT` 0.22, edge 0.7 | `ACCENT` 0.30 | `ACCENT` 0.18 |
| Icon button, icon toggle off, menu row | bare | fill 0.09 | fill 0.06 |
| egui widgets (global style) | fill 0.08 | fill 0.13 | fill 0.06 |
| Segment that isn't chosen | bare | fill 0.05 | fill 0.03 |
| List and sidebar row | bare | `hoverrow` | `hoverrow` |
| Text field | `field`, edge 0.11 | edge 0.18 | focused: `ACCENT` edge and a 2 px ring at `ACCENT` 30 % |
| Checkbox off | `field`, edge 0.38 | edge 0.55 | — |
| Checkbox on | `ACCENT_FILL` | `ACCENT_FILL_HOVER` | — |
| Sidebar section action | hidden until the header is hovered or the action focused | fill 0.1 | — |

- **Focus:** keyboard focus shows a 2 px ring, `ACCENT` at 80 %, just outside the control (`widgets::focus_ring`). Every clickable shows it; a focused field shows an `ACCENT` edge with a soft second ring instead. In menus, the focused row is highlighted like the row under the pointer.
- **Disabled:** the whole control fades to `widgets::DISABLED` (40 %), ignores the pointer, and reports itself as disabled. Its tooltip still shows, so use it to say why the control can't be used yet. Components follow `ui.is_enabled()`, so wrap a disabled group in `ui.add_enabled_ui(false, …)` rather than passing a flag to each control.
- **Selected:** `selrow` for rows, the raised thumb for segments, an accent tick in menus, `ACCENT_FILL` for checks.
- **Pointer:** the pointing hand appears only on links: `widgets::link`, and text styled like one in `c.link`, such as the moved-line pills of a diff. Buttons, rows and toggles keep the arrow, as on macOS and Windows 11.
- **Motion:** none beyond egui's defaults. State changes are immediate. The one exception is the activity indicator: a toolbar button whose job is running and the status bar show a turning arc while background work runs. Everywhere else, show waiting as text ("Loading…") or as a disabled control with a tooltip that says what it waits for. Don't use `ui.spinner`; a test checks it.

## Components

Each of these paints its states, shows the focus ring and reports its role to screen readers, so a hand-painted copy will drift.

### Buttons: `widgets::button`, `button_labeled`, `small`, `icon_button`

Pick a `Kind` by meaning:

- **Default:** a neutral raised fill with a faint edge, for most actions.
- **Primary:** a solid accent fill with white text, for the one main action of a dialog or form, such as Clone, Create Branch or Save. Use at most one per view, counting every pane that is visible at once, such as a list beside its detail, and never on every row of a list or to show which choice is current: that is what a segmented control or a toggle chip is for.
- **Success** and **Ai:** a tint with a coloured edge, for the main action of the commit panel and for AI actions.
- **Danger:** a red tint with red text, for destructive actions. Confirm them in a dialog. An action that can simply be redone, such as Unstage, is Default.

A form that isn't in a dialog, such as an inline edit card, ends like a dialog footer: its actions on the right, Cancel first and the Primary or Danger action last.

Pass a height from `theme::size`; the text size and padding follow from it (see [Type](#type)). `small` is a `CONTROL_SM` button. Put an icon before the text, not after it. An icon-only button, such as the AI button, uses `button_labeled` with empty text and an accessible name.

`icon_button` is a bare icon that shows a fill under the pointer. Its target is at least 20 × 20 px, and its tooltip is also its accessible name. In a painted row or bar, use `icon_button_at` with the rectangle: it is always there for the keyboard, and with `shown` false it stays invisible until the row is hovered or the button focused. `button_wide` is a button of a given width, such as the commit button across the bottom of the commit panel. `widgets::put` lays any of these out inside a painted rectangle.

A command is a button, never a link: Refresh, Retry, Load more, Clear, Select all and Cancel are `small` buttons (or `icon_button`s where a familiar icon says it, such as Refresh), even inside a banner or a list.

### Toggles: `widgets::toggle_chip`, `icon_toggle`, `segmented`

- **`toggle_chip`** is an option that stays on, such as Inline Blame, Outline, Aa or Fit. It looks like a Default button and turns accent-tinted while on. Use it in toolbars instead of `toggle_value`, and use a checkbox when the setting is part of a form.
- **`icon_toggle`** is the icon-only version for a dense toolbar, such as the diff view's display toggles. It is bare like an icon button while off.
- **`segmented`** shows two to five mutually exclusive views or values, such as Path or Tree, HTTPS or SSH, or Side by Side or Overlay. It is a recessed track with the chosen segment raised on a thumb. Pass a width to spread the segments evenly, or `None` to size them to their labels. Use it instead of `selectable_label` rows, hand-painted halves or a row of buttons with a Primary one.

### Checkbox: `widgets::checkbox`

A 16 px rounded box. Unchecked, it is an outlined field; checked, it is an `ACCENT_FILL` square with a white tick. The box is centred on its label's line and the whole row toggles it. When disabled, the box and label fade together. Write the label as a sentence that reads correctly when checked, and put help text below it, not inside it. For a checkbox drawn inside a custom row, such as the conflict tool's line picks, paint it with `widgets::paint_check` so it matches. Don't use `ui.checkbox`.

### Text fields: `widgets::field`, `field_with_id`, `masked_field`, `text_area`, `paint_field_frame`

The field colour, an `MD` radius, an edge that brightens under the pointer, and an `ACCENT` edge with a soft outer ring while focused. The placeholder is `fg3`, and it says what to type rather than what the field is called.

- `field` is single-line. Pass the text size that goes with its height: `SMALL` at `CONTROL_SM`, `BODY` above.
- Use `field_with_id` when other code focuses the field or checks its focus.
- `masked_field` hides a password or token.
- `text_area` is the multi-line field. Pass `code` for monospace.
- Custom fields, such as a search box with an icon, paint their frame with `paint_field_frame`, passing whether the pointer is over it, and put a `TextEdit` with `Frame::NONE` inside.

- `field_with_font` is the single-line field in any font, such as monospace for a key; the other single-line fields build on it.
- `text_area_with_id` is `text_area` with an id that other code focuses or reads.
- `field_box` is the frame of a field that holds more than a text edit, such as the commit summary with its AI button, or the stash message: put a `TextEdit` with `Frame::NONE` and the buttons inside. It shows the hover edge, the focus edge and the soft ring like the other fields.

Don't add a bare `egui::TextEdit` with egui's frame, and don't frame a field with `Frame::new().fill(c.field)`: use `field_box` or `paint_field_frame`.

### Combo boxes: `widgets::combo`

egui's combo box with GitCraft's chevron. It takes its height from `interact_size.y`, which forms raise to `size::CONTROL`, so it lines up with fields beside it. Fill it with `selectable_value`, or with `selectable_label` when choosing runs an action instead of setting a value: both draw the same combo-list row. Don't use `egui::ComboBox` directly.

### Links: `widgets::link`, `link_strong`

Link-coloured text that underlines under the pointer and shows the pointing hand. It reports the Link role. Use it only for text that opens something: a web page, a file or folder, a pull request, another view. A command that changes or reloads something is a button (see [Buttons](#buttons-widgetsbutton-button_labeled-small-icon_button)). `link_strong` is the semibold version, for the start screen and a toast's one action. Don't use `ui.link` or `ui.hyperlink`.

### Badges: `widgets::badge`, `paint_badge`

A short tag after a name, such as "In Use", "Private", "Locked", an ahead/behind count, or "partially staged". It is semibold `MICRO` text in a 16 px pill (`space::CHIP` padding, a 16 % tint of the tone, or `white(0.08)` for Neutral, and an edge at 35 %) in one `Tone`:

- **Accent:** what is current or in use. Light themes use the darker `ACCENT_FILL` for contrast.
- **Warn:** something that needs attention: locked, upstream gone.
- **Neutral:** plain facts: private, counts, partially staged.
- **Merged:** a merged pull request.

In a layout, use `badge`; `badge_size` measures one before it is placed. In a painted row, measure with `badge_galley` and `badge_width`, then draw with `paint_badge`. A badge whose colour is a status, such as an AI confidence, an agent's state or a pull request's checks, uses `status_badge`, or `paint_badge_frame` in a painted row. Don't paint a pill with a `Frame` or `rect`.

A notification count over an icon, such as on the bell or a toolbar button, uses `widgets::paint_count`: white bold text on an `ACCENT_FILL` pill, 14 px tall.

### Rows and navigation: `widgets::nav_row_bg`, `sidebar_row_bg`, `clickable`

- **Navigation sidebars**, such as the preference sections and the clone dialog's sources, use `nav_row_bg` at `NAV_ROW`: an inset rounded highlight, with a short accent pill on the selected row as in Windows 11 navigation.
- **Sidebar trees**, such as branches, remotes and worktrees, use `sidebar_row_bg` at `ROW`: the same inset highlight without the bar, as in macOS sidebars.
- **Table-like lists**, such as the graph, file lists and diff lines, keep full-width square rows so that columns and lines stay continuous.

A painted row or mark that no component fits uses `widgets::clickable(ui, rect, id, role, label, corner)`. It senses the click, reports the role and label, and shows the focus ring; you paint the content yourself, using the response for the hover and pressed states. If you need drag as well, use `ui.interact` and add `widget_info` and `focus_ring` yourself.

### Banners and callouts: `widgets::banner`, `callout`

- **`banner`** is a full-width status bar across the top of a pane, such as "Merging x into y", soloed branches, a bisect in progress or the graph's filters. It is `size::BAR` tall, a 12 % tint of its status colour (or the plain panel for `None`), with a `line` under it. Its text is `SMALL`, and its actions are `CONTROL_XS` or `small` buttons laid out left to right; when they don't fit, gather them under one `small` button with a menu, as the graph's Recovery button does.
- **`callout`** is an inset card inside a pane that explains a state and offers its actions, such as a stopped stash, an operation in progress, a delete confirmation or an empty list's hint. It is a 10 % tint with an edge at 50 % in its status colour, or a neutral well (`field` and `line`) for `None`, with an `MD` radius and `MD` × `SM` padding. It returns an `egui::Frame`: add an outer margin where the pane needs one, or a larger inner margin for a confirmation card.

Use the status colours by meaning (`BAD` for conflicts and deletion, `WARN` or `MODIFIED` for something in progress, `GOOD` for done), and don't paint a tinted `Frame` by hand.

### Plan stage cards: `widgets::stage_card`

A card for one stage of a plan or roadmap, such as the Feature Plan dialog's: a `panel2` card with an `LG` radius, a round 24 px mark, a semibold `TITLE` heading with a status badge after it, and the stage's items as a wrapped `SMALL` caption. Lay the cards one under another, `space::SM` apart, inside a dialog or pane.

- **The mark** is the stage's number in `fonts::bold(CAPTION)` on a faint neutral fill, or, once the stage is done, a tick on a `GOOD` tint with an edge at 35 %. Its tooltip and accessible name name the stage ("Stage 2").
- **The badge** tells how far along the stage is: `status_badge` in its status colour (`GOOD` for done, `WARN` for in progress), or a neutral `badge` for a stage that hasn't started.

### Section headers: `widgets::section_head`, and the sidebar's

A collapsible header with a chevron, a `BODY` title and optional trailing actions. The actions are `small` buttons. Check the room with `section_head_fits`, and use a shorter label, an icon or a menu when the title would be cut. Use it instead of `egui::CollapsingHeader`, in panes such as the commit panel's file lists.

The left sidebar has its own header, `left::section_head` (and `section_inner` inside `left.rs`), so that many sections stack compactly:

- 30 px tall, with a chevron, the section's 14 px icon, a semibold `SMALL` title and its count on the right.
- Its actions are 18 px icons (`header_icon`) left of the count: Refresh, the section's own action such as "+", and Focus. They are drawn only while the header is hovered or the action is focused, but they are always there for the keyboard. Refresh stays visible and fades to `DISABLED` while its list loads, with a tooltip that says so.
- Rows under it are `section_row` for items, and `action_row` for commands such as "Apply a patch file…": an icon and a label that ends with an ellipsis when the sidebar is narrow, with the full text as the tooltip. Don't put links or a row of buttons with a fixed indent in a sidebar section: they can't shrink.
- A control among the rows, such as the Pull Requests state filter, is a child too. Put `space::XS` above and below it, start it at `left::child_indent(depth)` (where the rows' icons start: 12 px plus 16 per level), end it `left::ROW_PAD` (12 px) before the right edge, and raise `interact_size.y` to `CONTROL_SM`. Rows that paint themselves take their indent and right padding from the same two values, so nothing drifts out of line.

### Row actions: `ctxmenu::attach_row`

A row with a context menu also gets a "⋮" button at its right end (`ROW_ACTIONS_W` wide) that opens the same menu, so that the menu is reachable without a right click. Leave that room free when you lay out the row.

### Menus

Menus come from craft-menu, and pop-ups and combo lists from `egui::Popup`. They all float on the raised surface (see [Elevation](#elevation)). Their rows are styled in one place, `MenuRows` in `theme.rs`, which applies to every egui button inside a pop-up but not to the menu bar, nor to a combo box placed in a pop-up, such as the notification filter, which keeps the look of the other combo boxes. egui's menus also clear the frame of the widgets inside them and cut their padding to 2 px, so draw such a combo box in a `ui.scope` that calls `widgets::control_style_in_popup`, as `notification_menu` does:

- Rows are `MENU_ROW` tall, with 8 px of room on each side and an `SM` highlight with no border.
- The row under the pointer or with keyboard focus gets a neutral fill. The current choice in a combo list gets a soft accent tint (`ACCENT` at 20 %, or 30 % under the pointer) with normal text, not an outline.
- Shortcuts stay right-aligned in the secondary colour, groups are divided by separators, and a destructive item keeps its red text.

**Context menus** are built as a list of `ctxmenu::Entry` and shown with `ctxmenu::show` (at least 220 px wide), or attached to a response with `ctxmenu::attach` (right click) or `ctxmenu::attach_row` (right click and the "⋮" button):

- `item(label, run)` is a command; `danger(label, run)` is a destructive one, in red; `off(entry, enabled)` disables an entry; `sub(label, entries)` opens a submenu; `Entry::Heading` and `Entry::Separator` group entries.
- `act(tab, action)` makes the `run` of an item that only performs a Git action on a tab.
- `check_column(on)` is the leading column of a hand-built row, with the tick when `on`.

**One leading column.** A menu row has at most one column before its label. That column holds an icon, or a tick in a menu of choices without icons, never both. Every row of a menu keeps the column so that the labels line up. Never type a `✓` into a label.

- **On/off options and choices in `ctxmenu` menus:** `ctxmenu::check(label, on, run)` for an entry, or `ctxmenu::check_row(ui, label, on, choice)` in a hand-built pop-up. A row with `on: None` keeps the column empty, and `ctxmenu::check_sub` opens a submenu from such a row. Screen readers hear a check item, or with `choice` a radio item.
- **Hand-built menus of one-of-a-set choices**, such as the zoom presets: `widgets::menu_row` with a `MenuLead` and `column: true`, which screen readers hear as a radio item. Size the pop-up with `widgets::menu_width`, and put `widgets::menu_heading` (semibold `CAPTION`) over a group.
- **When the rows already have icons**, mark the current one with a badge after its label using `widgets::menu_row_tagged`, as the profile menu does with "In Use".
- **The menu bar:** craft-menu only draws text, so `menu.rs` keeps one leading column free in every row and paints into it after the menus are drawn. A check item that is on gets the accent tick; craft-menu's own mark is a space that only tells the row apart. Each File, Edit and Help item gets an icon. When you add an item to one of those menus, give its command an icon in `item_icon`; a test fails until you do. The test checks each menu's own items, not those in submenus.

### Window chrome

The window's own bars have controls of their own, each in one place; reuse them for a new item in the same bar instead of painting another:

- **Toolbar buttons** (`toolbar.rs`, `tb`): an icon over an optional `CAPTION` label, with the notification count (`paint_count`) and the activity indicator.
- **Tab bar slots** (`icons::slot`): a bare icon in the tab bar, such as the bell or the tabs list, with the focus ring.
- **Status bar buttons** (`chrome.rs`, `status_button`): a small icon with an optional label, such as the activity log or the zoom.
- **The AI button** (`right.rs`, `ai_button`): the AI action inside a field, tinted in `AI`.
- **The right panel's header** (`right.rs`, `panel_header`): a `size::BAR` row with the panel's actions.
- **Start screen buttons** (`chrome.rs`, `big_button`): 40 px buttons with `TITLE` text. They put the external-link icon after the label on purpose, to mark that it opens a web page.

### Tooltips

Use `.tip(text)` from `widgets::Tip`, never `on_hover_text`. It draws the themed tooltip surface. Keep a tooltip to one sentence, and name the shortcut when there is one.

### Other shared pieces

Reach for these before painting your own:

- `chevron`: the disclosure chevron of trees and headers.
- `status_mark`: the 14 px file-status mark.
- `counts`: the "✎ n + n − n" change counts.
- `paint_avatar_source` and `paint_avatar_url`: a round author picture, or initials on the author's colour (`author_color`, `initials`).
- `lane_color`, `mix` and `mix_over`: graph lane colours, and a colour blended over the app background or a given one.
- `avatar_url`: the picture address for an author, used with `paint_avatar_url`.
- `splitter`: a draggable divider between panes.
- `format_date` and `timeline`: dates and "n days ago".

### Notifications

A toast is a `panel2` card with an `LG` radius and an edge in its status colour. It has a painted status icon (`CheckCircle2` in `GOOD`, `AlertTriangle` in `BAD`), the message in `SMALL`, and an `icon_button` to dismiss it. Don't put typed signs such as ✓ or × in its text.

### Dialogs: `dialogs::Dialog`

A semibold `TITLE` with a close button, then the body, then a footer with the actions on the right: Cancel, then the primary action last. Form dialogs lay their fields out in a label column and a control column, one `CONTROL` line per field. Use the existing `Dialog` and `Field` kinds rather than building a window. In that grid:

- A **folder field** (`FieldKind::Folder`) has a Browse button with a folder icon, `space::SM` after the field, ending on the same right edge as the fields above and below.
- A **destination** (`FieldKind::Destination`) is a read-only well, not a line of text: a faint fill with a `line` edge, a folder mark (accent once there is a path), and the path in monospace, shortened from the middle (`fit_path`) with the full path as its tooltip. On Windows it shows one separator throughout.
- **Check boxes** form one group under a single grid label, **Options**, each named beside its box. Give each a `help` line: it shows under the label, where the label starts, and as the box's tooltip. Fields that only apply while a box is on (`when`) follow it directly.
- Every field that isn't obvious from its label gets a `help` line, in `CAPTION` and `fg2`. The askpass window is a separate process, but it uses the same style, title, field and buttons.

## Layout

These are the alignment rules. Most visual inconsistencies come from breaking one of them:

- **One row, one height.** Controls placed side by side use the same height from `theme::size`, so that their centres line up. Don't mix a 22 px egui button with 24 px ones; raise `interact_size.y` for the row, or use the shared components.
- **Centre on the first line.** A label beside a control is centred vertically on the control's first line, not on the whole stack below it. In a form, each control sits on a line one control tall (`size::CONTROL`), as `row` in the preferences and the dialog form grid do. If a control sits above other content in a vertical layout, wrap it in a line of that height (`control_line` in the preferences) so that it doesn't rise to the top.
- **Centre text by its galley.** Place text at `rect.center().y - galley.size().y / 2.0`, or with `Align2::LEFT_CENTER`. Don't add hand-tuned pixel offsets.
- **Size checkboxes to their content.** A checkbox with an empty label takes only the box's width, so that it lines up with the left edge of the fields and buttons in the same column.
- **Let text decide widths.** Measure labels (`widgets::button_width`, `badge_width`, `layout_no_wrap`) instead of assuming English widths. When room runs out, use `widgets::fit` or `widgets::fit_path` to end the text with an ellipsis, or wrap the row.
- **Spacing separates, lines divide.** In forms and dialogs, separate groups with `space::LG` or `space::XL`, not with `ui.separator()`. A line goes only between a header or toolbar and the list under it, and between menu groups.
- **Sliders for continuous values.** Use a `Slider` or `DragValue` for a continuous amount, such as zoom, opacity or a number of lines, and keep them in pop-ups and pane toolbars. Choices use a segmented control or a combo box.

Row heights:

| Row | Height |
| --- | --- |
| List and tree rows: files, branches, remotes | 24 (`size::ROW`) |
| Graph rows | 28 (`m::GRAPH_ROW_HEIGHT`, from the layout metrics) |
| Command palette rows | 30 |
| Menu rows | 26 (`MENU_ROW`) |
| Navigation sidebar rows | 32 (`size::NAV_ROW`) |
| Two-line rows: agents, pull requests, repository cards | 40–48 |
| Panel headers and pane toolbars | 30 (`size::BAR`) |

## Exceptions

These are the only places where a value doesn't come from a token. Name the reason in a comment where you use one:

- **`menu_margin` is 6.** This matches craft-menu's own menus, so that the menu bar and the pop-ups look the same.
- **`space::CHIP` (6 × 2).** Small text sits centred in a 16 px badge with this padding.
- **Token minus 1 px.** A frame with a 1 px inside stroke may shrink its content by a token minus 1 (for example `space::XS - 1.0`), so that the content lines up with an unframed neighbour.
- **Fixed text sizes.** These keep their own sizes, written as literals next to a comment:
  - avatar initials, which scale with the picture;
  - the 10 px file-status glyph inside its 14 px mark;
  - the count under an icon in the collapsed sidebar strip, and the count in `paint_count` (9.5);
  - the initials in the graph's small avatars (7.5);
  - the window title (13.5), and the repository and branch names in the toolbar (15);
  - the markdown heading ramp (20, 17, 15, 14, then `BODY`);
  - the user's editor and terminal font preferences.
- **Field padding of 6 above and below a text area**, which centres its first line as in a 28 px field.
- **The command palette** has a 38 px field and a deeper shadow than other pop-ups, because it is the window's main overlay.
- **The terminal** keeps its own ANSI colour table, as terminal programs expect.

## Accessibility

- Give every custom widget a role and a label, with `widgets::clickable` or `response.widget_info(...)`, and set `selected` or `expanded` where they apply. The components above already do this.
- Keep everything reachable with the keyboard and show focus.
- Respect contrast in every theme, including the high-contrast ones, which strengthen edges and secondary text.
- Don't rely on colour alone: status uses icons and marks (✎ + −), and errors use text.

## Interface text

Every string a person reads comes from the Fluent catalogs; see [TRANSLATING.md](TRANSLATING.md). Layouts must work with text 40 % longer than English. Check with `--language pseudo`.

## Checking a change

1. Use the tokens and components above. A raw number in a painter or font call is a smell: if no token fits, add one here or list the value under [Exceptions](#exceptions). The tests check that the type table matches `theme::text`, and that no screen uses `on_hover_text`, `toggle_value`, `ui.spinner` or a literal font size in `FontId`, `fonts::semibold`, `fonts::bold` or `.size`.
2. Take screenshots in the dark and light themes, and in the high-contrast themes for anything with edges or secondary text:

   ```sh
   cargo run --locked --example ui_shot -- ./demo ./pictures --discard-edits --theme light wait:800 shot key:Ctrl+Comma wait:400 shot
   ```

   To inspect alignment closely, zoom with `key:Ctrl+Equals` before `shot`. See [TESTING.md](../TESTING.md#scripted-screenshots-without-a-display).
3. Look for:
   - rows whose controls don't share a centre line;
   - mixed control heights in one row;
   - text that is cut or overflows;
   - hover, pressed, focus or disabled states that are missing.
4. Run `cargo test --locked -p gitcraft -- --test-threads=1`. The palette tests check contrast.
