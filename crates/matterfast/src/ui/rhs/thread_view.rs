use fiber::prim::{column, composer_dock};
use fiber::{ActivePalette as _, ActiveScale as _, Busy, Command, TextField};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{div, list, AnyElement, App};

use super::thread_row::ThreadRow;
use crate::ui::autocomplete::Composer;
use crate::ui::chat::{completion_keys, completion_list};
use crate::ui::kit::{self, Lucide};
use crate::ui::message::{self, RowOptions};
use crate::ui::Ui;

pub(super) fn thread_view(ui: &Rc<Ui>, cx: &App) -> AnyElement {
    let panel = &ui.right;
    if !panel.thread_loaded.get() {
        return div()
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(Busy::new("thread-loading").label("Loading thread…"))
            .into_any_element();
    }

    let scale = cx.scale();
    let list_state = panel.list.clone();
    let row_ui = ui.clone();
    let rows = list(list_state.clone(), move |index, _, cx| {
        let rows = row_ui.right.thread.borrow();
        let palette = cx.palette();
        let scale = cx.scale();
        match rows.get(index) {
            Some(ThreadRow::Divider(label)) => div()
                .px(scale.space_m)
                .py(scale.space_xs)
                .child(kit::labelled_rule(label.clone(), None, cx))
                .into_any_element(),
            Some(ThreadRow::Post {
                post,
                grouped,
                body,
            }) => {
                let rendered = message::row(
                    &row_ui,
                    post,
                    body,
                    RowOptions {
                        grouped: *grouped,
                        // We are already in the thread.
                        show_thread_footer: false,
                        highlight: false,
                    },
                    cx,
                );
                // The root message anchors the thread in a subtle tonal card
                // inset evenly from the pane's edges.
                if index == 0 {
                    div()
                        .w_full()
                        .px(scale.space_m)
                        .pb(scale.space_xs)
                        .child(
                            div()
                                .w_full()
                                .p(scale.space_xs)
                                .rounded(scale.radius_container)
                                .bg(palette.surface_container)
                                .child(rendered),
                        )
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .px(scale.space_s)
                        .when(!*grouped, |wrap| wrap.pt(scale.space_xs))
                        .child(rendered)
                        .into_any_element()
                }
            }
            None => div().into_any_element(),
        }
    })
    .size_full()
    .py_2();

    let mut pane = column().flex_1().min_h_0().child(
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                fiber::prim::list_scrollbar(div().size_full().child(rows), &list_state, cx),
            )
            // Over the bottom of the replies, just above the box it answers.
            .when_some(completion_list(ui, Composer::Thread, cx), |replies, list| {
                replies.child(list)
            }),
    );

    if let Some(composer) = panel.composer.borrow().clone() {
        pane = pane.child(
            div()
                .flex_none()
                .w_full()
                .px(scale.space_m)
                .pt(scale.space_xs)
                .pb(scale.space_m)
                .child(
                    composer_dock(cx)
                        .child(
                            div().flex_1().min_w_0().child(
                                TextField::new(&composer)
                                    .borderless(true)
                                    .on_key(completion_keys(ui, Composer::Thread))
                                    .on_paste({
                                        let ui = ui.clone();
                                        move |item, window, cx| {
                                            crate::ui::paste_link::pasted(
                                                &ui,
                                                Composer::Thread,
                                                item,
                                                window,
                                                cx,
                                            )
                                        }
                                    }),
                            ),
                        )
                        .child(
                            Command::new("reply", "Reply  (Enter)")
                                .icon(Lucide::SendHorizontal)
                                .primary()
                                .on_trigger(ui.run(|ui, cx| ui.right.submit(ui, cx)))
                                .as_icon_button(),
                        ),
                ),
        );
    }
    pane.into_any_element()
}
