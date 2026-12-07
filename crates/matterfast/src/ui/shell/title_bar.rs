use fiber::prim::row;
use fiber::AppFrame;
use gpui_kit::prelude::*;
use gpui_kit::{Context, MouseButton, Window};

use super::column_width::column_width;
use super::pretty_server::pretty_server;
use super::shell_view::Shell;
use crate::ui::kit::{self, Lucide};
use crate::ui::MenuAction;

impl Shell {
    /// Configures the design system's [`AppFrame`] header: the application's
    /// title and server on the left, the live search bar in the search slot,
    /// and the inbox button on the right.
    pub(super) fn apply_header(
        &self,
        frame: AppFrame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AppFrame {
        let Some(ui) = self.session().cloned() else {
            return frame.headline("Matterfast", "");
        };
        let width = f32::from(window.viewport_size().width);
        let server = pretty_server(ui.state.borrow().client.site_url());
        let mentions = ui.mentions.get();

        let search = crate::ui::search::render(
            &ui,
            column_width(width, 0.32, 150.0, 380.0),
            window,
            cx,
        );

        let inbox_open = ui.channels.showing_inbox();
        let actions = row()
            .id("title-inbox")
            .flex_none()
            .gap_1()
            .items_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(mentions > 0, |inbox| {
                inbox.child(kit::mention_badge(mentions, false, cx))
            })
            .child(
                kit::icon_button("title-inbox-button", Lucide::Inbox, "Inbox")
                    .checked(inbox_open)
                    .on_trigger({
                        let shell = cx.weak_entity();
                        move |_, cx| {
                            shell
                                .update(cx, |shell, cx| shell.menu(MenuAction::OpenInbox, cx))
                                .ok();
                        }
                    })
                    .as_icon_button(),
            );

        frame
            .headline("Matterfast", server)
            .search_bar(search)
            .bar(actions)
    }
}
