use fiber::prim::{column, row, translated_layer, Text};
use fiber::{ActivePalette as _, ActiveScale as _};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ElementId, SharedString, Window};

use super::channel_row::{channel_row, Fit};
use super::channel_sidebar::ROW_HEIGHT;
use super::folders::build_folders;
use super::main_menu::main_menu;
use super::switcher::switcher;
use crate::ui::kit::{self, Lucide};
use crate::ui::{MenuAction, Ui};

/// Draws the sidebar. `dock` is the call dock, which is pinned under the
/// channel list for as long as a call runs.
pub fn render(
    ui: &Rc<Ui>,
    dock: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let st = ui.state.borrow();
    let palette = cx.palette();
    let scale = cx.scale();
    let collapsed = ui.pages.collapsed.get();
    let searching = collapsed && ui.search_box.compact_expanded();
    let heading: SharedString = if ui.channels.showing_inbox() {
        "Inbox".into()
    } else if let Some(id) = ui.channels.folder() {
        st.folders()
            .into_iter()
            .find(|folder| folder.id == id)
            .map(|folder| folder.display_name.clone().into())
            .unwrap_or_else(|| "All".into())
    } else {
        "All".into()
    };
    let categories: Vec<String> = st
        .folders()
        .into_iter()
        .map(|folder| folder.id.clone())
        .collect();
    let open = ui
        .channels
        .folder()
        .and_then(|id| categories.iter().position(|folder| *folder == id));
    let now = match (ui.channels.showing_inbox(), open) {
        (true, _) => 0,
        (false, None) => 1,
        (false, Some(index)) => index + 2,
    };
    ui.channels.set_tab_order(now, categories.len() + 2);
    drop(st);

    let header = row()
        .id("sidebar-header")
        .flex_none()
        .h(scale.row)
        .px(scale.space_m)
        .gap(scale.space_xs)
        .items_center()
        .when(collapsed, |bar| bar.child(switcher(ui, cx)))
        .child(if searching {
            column()
                .flex_1()
                .min_w_0()
                .child(crate::ui::search::render(
                    ui,
                    (f32::from(window.viewport_size().width) - 128.0).max(100.0),
                    window,
                    cx,
                ))
                .into_any_element()
        } else {
            Text::body(heading).strong().truncate().grow().into_any_element()
        })
        .child(if searching {
            kit::icon_button("close-search", Lucide::X, "Close search")
                .on_trigger(ui.run(|ui, cx| {
                    ui.search_box.collapse_compact(cx);
                    ui.channels.refresh(cx);
                }))
                .as_icon_button()
        } else if collapsed {
            kit::icon_button(
                "sidebar-search",
                Lucide::Search,
                "Search messages  (Ctrl+F)",
            )
            .on_trigger(ui.run(|ui, cx| ui.menu_action(MenuAction::FocusSearch, cx)))
            .as_icon_button()
        } else {
            kit::icon_button("find-channel", Lucide::ListFilter, "Find channel  (Ctrl+K)")
                .on_trigger(ui.run(|ui, cx| ui.menu_action(MenuAction::QuickSwitch, cx)))
                .as_icon_button()
        })
        .child(main_menu(ui));

    let strip = (collapsed && !searching)
        .then(|| build_folders(ui, cx).strip(window, cx))
        .flatten();

    let pane = column()
        .size_full()
        // Rows on their way in from a side are not drawn past the column.
        .overflow_hidden()
        .when(collapsed, |pane| pane.bg(palette.surface))
        .text_color(palette.on_surface)
        .child(header)
        .children(strip);

    let slide = ui.channels.advance(window);
    let current = page(ui, now, &categories, cx);
    let neighbor = if slide < 0.0 {
        now.checked_add(1)
    } else {
        now.checked_sub(1)
    }
    .filter(|next| *next < categories.len() + 2 && slide != 0.0);
    let body = column()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .child(ui.channels.body.measure())
        .child(translated_layer(
            page_id(now, &categories),
            &ui.channels.body,
            slide,
            current,
        ))
        .when_some(neighbor, |body, next| {
            let offset = slide + if slide < 0.0 { 1.0 } else { -1.0 };
            body.child(translated_layer(
                page_id(next, &categories),
                &ui.channels.body,
                offset,
                page(ui, next, &categories, cx),
            ))
        });
    pane.child(body)
        .when_some(dock, |pane, dock| pane.child(dock))
        .into_any_element()
}

fn page(ui: &Rc<Ui>, index: usize, categories: &[String], cx: &mut App) -> AnyElement {
    if index == 0 {
        return crate::ui::rhs::inbox_view(ui, cx);
    }
    let folder = index
        .checked_sub(2)
        .and_then(|index| categories.get(index))
        .cloned();
    let st = ui.state.borrow();
    let (state, rows) = ui.channels.rows(
        folder.clone(),
        &st.chat_list(folder.as_deref()),
        fiber::prim::rem_size(cx),
    );
    drop(st);
    let last = rows.len().saturating_sub(1);
    let row_ui = ui.clone();
    let channels = state.view(move |index, _, cx| {
        let began = std::time::Instant::now();
        let st = row_ui.state.borrow();
        let row = rows
            .get(index)
            .and_then(|id| st.channels.get(id))
            .map(|channel| channel_row(&row_ui, channel, &st, Fit::LIST, cx))
            .unwrap_or_else(|| column().h(ROW_HEIGHT).into_any_element());
        crate::ui::frame_log::row(crate::ui::Part::Sidebar, began);
        column()
            .w_full()
            .when(index == last, |row| row.pb_2())
            .child(row)
            .into_any_element()
    });
    column()
        .id("channels")
        .size_full()
        .min_h_0()
        .px_1p5()
        .pt_1()
        .child(channels)
        .into_any_element()
}

fn page_id(index: usize, categories: &[String]) -> ElementId {
    let key = match index {
        0 => "inbox",
        1 => "all",
        index => categories
            .get(index - 2)
            .map(String::as_str)
            .unwrap_or("all"),
    };
    ElementId::Name(format!("category-page-{key}").into())
}
