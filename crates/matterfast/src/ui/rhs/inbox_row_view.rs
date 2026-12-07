use fiber::prim::{self, column};
use fiber::{ActiveColors as _, ActivePalette as _, ActiveScale as _};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, FontWeight};

use super::inbox_row::InboxRow;
use super::panel_mode::PanelMode;
use super::target::Target;
use crate::timefmt::format_relative;
use crate::ui::sidebar::{
    INBOX_ANSWERS as ANSWERS, INBOX_FACE, INBOX_HEADING as HEADING, INBOX_ROW, INBOX_SAID as SAID,
};
use crate::ui::{channel_avatar, kit};
use crate::ui::{message, Action, Ui};

pub(super) fn inbox_row_view(ui: &Rc<Ui>, index: usize, row: &InboxRow, cx: &App) -> AnyElement {
    let colors = cx.colors();
    let scale = cx.scale();
    let muted = colors.muted;

    // The three lines are set tight, each to a height of its own, so that
    // together they are a little shorter than the face beside them: the face
    // is what the row is as tall as, and the text does not stand out past
    // it at the top or the bottom.
    let mut body = prim::column().flex_1().min_w_0().child(
        prim::row()
            .h(HEADING)
            .line_height(HEADING)
            .gap_1p5()
            .items_center()
            .child(
                column()
                    .min_w_0()
                    .truncate()
                    .text_size(scale.body)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(row.channel.clone()),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(muted)
                    .child(row.author.clone()),
            )
            // Why an old message is in a list of new things.
            .when(row.saved, |heading| {
                heading.child(
                    column()
                        .flex_none()
                        .text_xs()
                        .text_color(muted)
                        .child(kit::Lucide::Bookmark),
                )
            })
            .child(
                column()
                    .flex_none()
                    .text_xs()
                    .text_color(muted)
                    .child(format_relative(row.at)),
            ),
    );
    // One line of what was said: the row is something to recognise a thread
    // by, and the thread is a press away.
    body = body.child(
        column()
            .h(SAID)
            .line_height(SAID)
            .truncate()
            .text_size(scale.small)
            // The source is the primary identity; the preview is secondary.
            .text_color(muted)
            .child(row.preview.clone()),
    );

    // The third line is there for every row, so that all of them are one
    // height. Only a followed thread comes with its numbers; of the others
    // it is known what they are.
    let (replies, unread_replies, unread_mentions) = row.counts.unwrap_or_default();
    let answers = match (&row.target, row.counts) {
        (_, Some(_)) if replies > 0 => {
            format!("{replies} {}", message::plural(replies, "reply", "replies"))
        }
        (Target::Thread { .. }, None) => "A reply in a thread".to_string(),
        _ => "No replies".to_string(),
    };
    // A badge is taller than the line it is on, and hangs over it rather
    // than push the row apart.
    let mut footer = prim::row()
        .h(ANSWERS)
        .line_height(ANSWERS)
        .gap_1p5()
        .items_center()
        .child(column().text_xs().text_color(muted).child(answers));
    if unread_mentions > 0 {
        footer = footer.child(kit::mention_badge(unread_mentions, false, cx));
    } else if unread_replies > 0 {
        footer = footer.child(kit::with_tooltip(
            "unread",
            kit::unread_dot(cx),
            "Unread replies",
        ));
    }
    body = body.child(footer);

    // The thread open beside the conversation is the row that is lit, the
    // way the open conversation is in a list of them.
    let selected = match (ui.right.mode(cx), &row.target) {
        (
            PanelMode::Thread(open),
            Target::Followed { root_id, .. } | Target::Thread { root_id, .. },
        ) => open == *root_id,
        _ => false,
    };
    let target = row.target.clone();
    let palette = cx.palette();
    prim::row()
        .id(("inbox-row", index))
        .w_full()
        .h(INBOX_ROW)
        .items_center()
        .gap(scale.space_m)
        .px(scale.space_m)
        .rounded(scale.radius_container)
        .cursor_pointer()
        .when(selected, |row| row.bg(colors.nav_selected))
        .when(!selected, |row| row.hover(|style| style.bg(colors.hover)))
        .child({
            let size = f32::from(INBOX_FACE.to_pixels(fiber::prim::rem_size(cx)));
            let channel_id = match &row.target {
                Target::Thread { channel_id, .. }
                | Target::Message { channel_id, .. }
                | Target::Followed { channel_id, .. } => channel_id,
            };
            let st = ui.state.borrow();
            let face = match st.channel(channel_id) {
                Some(channel) => channel_avatar::avatar(ui, channel, &st, size, cx),
                None => channel_avatar::named(&row.channel, size).into_any_element(),
            };
            // Channel/DM avatar at the exact same size as every other inbox row,
            // with the reply author tucked cleanly into the lower-right corner.
            column()
                .relative()
                .size(INBOX_FACE)
                .flex_none()
                .child(face)
                .child(
                    column()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .p_0p5()
                        .rounded_full()
                        .bg(if selected {
                            colors.nav_selected
                        } else {
                            palette.surface
                        })
                        .child(kit::avatar(ui, &row.user_id, &row.author, size * 0.45)),
                )
        })
        .child(body)
        // The whole entry is one target.
        .on_click(ui.click(move |ui, cx| {
            ui.dispatch(
                match target.clone() {
                    Target::Thread {
                        channel_id,
                        root_id,
                    } => Action::OpenPost(channel_id, root_id),
                    Target::Message {
                        channel_id,
                        post_id,
                    } => Action::JumpToPost(channel_id, post_id),
                    // A thread whose channel is not known — the server left
                    // it out — still opens, beside what is on screen.
                    Target::Followed {
                        channel_id,
                        root_id,
                    } if channel_id.is_empty() => Action::OpenThread(root_id),
                    Target::Followed {
                        channel_id,
                        root_id,
                    } => Action::OpenPost(channel_id, root_id),
                },
                cx,
            )
        }))
        .into_any_element()
}
