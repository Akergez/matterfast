use fiber::prim::{column, row, SelectableSurface, Text};
use fiber::{ActiveColors as _, ActiveScale as _, Command, ItemActions};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{rems, AnyElement, App, ElementId, Rems};
use mattermost_api::models::Channel;

use super::call_badge::call_badge;
use super::channel_sidebar::ROW_HEIGHT;
use super::preview::{preview, Preview};
use super::row_menu::row_menu;
use crate::state::AppState;
use crate::timefmt::format_chat_time;
use crate::ui::channel_avatar;
use crate::ui::kit;
use crate::ui::message::{custom_status_tooltip, emoji_element, status_is_live};
use crate::ui::rhs::PanelMode;
use crate::ui::{Action, Ui};

/// How big a conversation's row is drawn: the face at its start, and the
/// row itself. Both in rems, so that a row is as many lines of its own text
/// tall at any size of text, and the face stays as tall as those lines.
#[derive(Clone, Copy)]
pub(crate) struct Fit {
    face: Rems,
    height: Rems,
    /// Whether threads have rows of their own in the same list. Where they
    /// do, an open thread is the row that is lit, and the conversation it
    /// is in is not lit as well.
    among_threads: bool,
    /// How tall the two lines are, and the room left under them where the
    /// rows around have a third. Each line has its height whether or not
    /// there is anything on it: a row with nothing said in it would
    /// otherwise have its name in the middle, and the names of a list would
    /// not be evenly apart. Together they are a little under the face.
    heading: Rems,
    detail: Rems,
    spare: Option<Rems>,
}

impl Fit {
    /// In the list of conversations: a face, and two lines beside it.
    pub(crate) const LIST: Fit = Fit {
        face: rems(2.5),
        height: ROW_HEIGHT,
        among_threads: false,
        heading: rems(1.25),
        detail: rems(1.125),
        spare: None,
    };
    /// In the inbox, between threads, which are three lines tall with a
    /// face to match: a conversation there stands as tall as its
    /// neighbours, so that the text of one row starts under the text of
    /// the last.
    pub(crate) const INBOX: Fit = Fit {
        face: INBOX_FACE,
        height: INBOX_ROW,
        among_threads: true,
        heading: INBOX_HEADING,
        detail: INBOX_SAID,
        spare: Some(INBOX_ANSWERS),
    };
}

/// How tall each of the three lines of a row of the inbox is: who and where,
/// what was said, and how many answered. Set tight, so that together they
/// are a little shorter than the face beside them — the text does not stand
/// out past the face at the top or the bottom.
pub(crate) const INBOX_HEADING: Rems = rems(1.125);
pub(crate) const INBOX_SAID: Rems = rems(1.);
pub(crate) const INBOX_ANSWERS: Rems = rems(0.875);

/// The face of a row of the inbox: matches the list avatar size so every
/// entity in the inbox (DM, channel, or thread) shares one consistent circle.
pub(crate) const INBOX_FACE: Rems = rems(2.5);
/// A row of the inbox: its face, and room around it.
pub(crate) const INBOX_ROW: Rems = rems(4.5);

pub(crate) fn channel_row(
    ui: &Rc<Ui>,
    channel: &Channel,
    st: &AppState,
    fit: Fit,
    cx: &App,
) -> AnyElement {
    let colors = cx.colors();
    let scale = cx.scale();
    let title = st.channel_title(channel);
    let unread = st.unread(&channel.id);
    let in_thread = matches!(ui.right.mode(cx), PanelMode::Thread(_));
    let selected = st.current_channel.as_deref() == Some(channel.id.as_str())
        && !(fit.among_threads && in_thread);
    let teammate = channel.dm_teammate_id(&st.me.id);

    let face = channel_avatar::avatar(
        ui,
        channel,
        st,
        f32::from(fit.face.to_pixels(fiber::prim::rem_size(cx))),
        cx,
    );

    // The first line: who, and when they were last written to.
    let mut heading = row()
        .h(fit.heading)
        .line_height(fit.heading)
        .gap_1p5()
        .items_center()
        .child(
            if fit.among_threads || (unread.is_unread() && !unread.muted) {
                Text::body(title).strong().truncate().grow()
            } else {
                Text::body(title).truncate().grow()
            },
        );
    // A DM is a person, and their status says whether writing to them is
    // worth doing now.
    if let Some(status) = teammate
        .and_then(|id| st.users.get(id))
        .and_then(|user| user.custom_status())
        .filter(|status| !status.emoji.is_empty() && status_is_live(status))
    {
        heading = heading.child(kit::with_tooltip(
            "status",
            emoji_element(ui, &status.emoji, 16.),
            custom_status_tooltip(&status),
        ));
    }
    heading = heading.child(Text::small(format_chat_time(channel.last_post_at)).muted());

    // The second: what was said last, and what is waiting.
    let quiet = colors.muted;
    let said = |author: Option<String>, text: String| match author {
        Some(author) => format!("{author}: {text}"),
        None => text,
    };
    let line = row().flex_1().min_w_0().truncate().text_size(scale.small);
    let line = match preview(channel, st) {
        Preview::Draft(text) => line.text_color(quiet).child(
            row()
                .gap_1()
                .child(Text::small("Draft:").tone(fiber::Tone::Danger))
                .child(text),
        ),
        Preview::Last { author, text } => line.text_color(quiet).child(said(author, text)),
        // Greyer than a line that is the news, and marked: the dot says
        // there is something newer that is not here to be read yet.
        Preview::Stale { author, text } => line
            .text_color(quiet.opacity(0.6))
            .child(format!("\u{2022} {}", said(author, text))),
        Preview::Nothing => line,
    };
    let mut detail = row()
        .h(fit.detail)
        .line_height(fit.detail)
        .gap_1p5()
        .items_center()
        .child(line);

    // A call in this channel matters more than an unread badge, so it goes
    // first and is always shown.
    if let Some(people) = st.active_calls.get(&channel.id) {
        detail = detail.child(call_badge(ui, people, st, cx));
    }
    if unread.mentions > 0 {
        detail = detail.child(kit::mention_badge(unread.mentions, unread.urgent, cx));
    } else if unread.is_unread() && !unread.muted {
        detail = detail.child(kit::unread_dot(cx));
    }

    let content = row()
        .w_full()
        .h(fit.height - rems(0.125))
        .px(scale.space_m)
        .gap(scale.space_m)
        .items_center()
        .child(face)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(rems(0.125))
                .child(heading)
                .child(detail)
                .when_some(fit.spare, |lines, spare| lines.child(column().h(spare))),
        );

    let entries = row_menu(&channel.id, st);
    let menu_ui = ui.clone();
    let channel_id = channel.id.clone();
    let select = channel.id.clone();
    // Choosing a conversation is choosing all of it: a thread that was open
    // beside the last thing looked at is put away, and this row is the one
    // that is lit.
    let activate = ui.run(move |ui, cx| {
        if matches!(ui.right.mode(cx), PanelMode::Thread(_)) {
            ui.dispatch(Action::CloseRightPanel, cx);
        }
        ui.dispatch(Action::SelectChannel(select.clone()), cx)
    });
    // Mute it, mark it, or file it under a different category: all things
    // people expect to reach from the row itself rather than from a settings
    // screen.
    let actions = entries.into_iter().enumerate().fold(
        ItemActions::new().title(channel.display_name.clone()),
        |actions, (index, (label, action))| {
            let channel_id = channel_id.clone();
            actions.command(
                Command::new(("row-action", index), label).on_trigger(menu_ui.run(
                    move |ui, cx| ui.dispatch(Action::Row(channel_id.clone(), action.clone()), cx),
                )),
            )
        },
    );
    SelectableSurface::new(
        ElementId::Name(format!("channel-{}", channel.id).into()),
        content,
        activate,
    )
    .selected(selected)
    .muted(unread.muted)
    .actions(actions)
    .into_any_element()
}
