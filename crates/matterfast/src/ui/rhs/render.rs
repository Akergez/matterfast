use fiber::prim::{column, row};
use fiber::{ActivePalette as _, ActiveScale as _, ButtonGroup, Command};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{div, AnyElement, App, FontWeight};

use super::panel_mode::PanelMode;
use super::search_view::search_view;
use super::thread_view::thread_view;
use crate::ui::kit::{self, Lucide};
use crate::ui::{Action, Ui};

/// Draws the supporting pane (thread or search), or nothing when hidden.
pub fn render(ui: &Rc<Ui>, cx: &mut App) -> Option<AnyElement> {
    let panel = &ui.right;
    let mode = panel.mode(cx);
    let (title, subtitle) = match &mode {
        PanelMode::Hidden => return None,
        PanelMode::Thread(_) => ("Thread", panel.thread_channel.borrow().clone()),
        PanelMode::Search(terms) => ("Search", terms.clone()),
    };

    let palette = cx.palette();
    let scale = cx.scale();

    let mut actions = ButtonGroup::new("rhs-actions");
    // Following a thread is how you keep getting told about it after you stop
    // being mentioned in it, so it belongs on the thread itself.
    if matches!(mode, PanelMode::Thread(_)) {
        let following = panel.following.get();
        actions = actions.command(
            Command::new("follow", if following { "Following" } else { "Follow" })
                .icon(if following {
                    Lucide::BellRing
                } else {
                    Lucide::Bell
                })
                .checked(following)
                .on_trigger(ui.run(move |ui, cx| {
                    ui.dispatch(Action::FollowThread(!following), cx)
                })),
        );
    }
    actions = actions.icon(
        kit::icon_button("close-panel", Lucide::X, "Close panel")
            .on_trigger(ui.run(|ui, cx| ui.dispatch(Action::CloseRightPanel, cx))),
    );

    let header = row()
        .flex_none()
        .h(scale.row)
        .px(scale.space_m)
        .gap(scale.space_s)
        .items_center()
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(scale.body)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(palette.on_surface)
                        .child(title),
                )
                .when(!subtitle.is_empty(), |column| {
                    column.child(
                        div()
                            .truncate()
                            .text_size(scale.small)
                            .text_color(palette.on_surface_variant)
                            .child(subtitle),
                    )
                }),
        )
        .child(actions);

    let body = match mode {
        PanelMode::Thread(_) => thread_view(ui, cx),
        PanelMode::Search(_) => search_view(ui, cx),
        PanelMode::Hidden => return None,
    };

    let compact = ui.pages.collapsed.get();
    Some(
        column()
            .id("right-panel")
            .size_full()
            .when(compact, |panel| panel.bg(palette.surface))
            .child(header)
            .child(body)
            .into_any_element(),
    )
}
