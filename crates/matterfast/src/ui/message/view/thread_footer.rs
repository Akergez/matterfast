use fiber::prim::row;
use fiber::{ActivePalette as _, ActiveScale as _, Icon, Sizable as _};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{div, rems, AnyElement, ElementId, FontWeight};
use mattermost_api::models::Post;

use crate::state::AppState;
use crate::ui::kit::Lucide;
use crate::ui::message::rules::plural;
use crate::ui::{kit, Action, Ui};

/// How many repliers to show before the count speaks for itself.
const THREAD_FACES: usize = 5;

/// The "N replies" Material 3 tonal reply chip: participant avatars, reply
/// count, and a trailing chevron, clickable as one pill.
pub(super) fn thread_footer(
    ui: &Rc<Ui>,
    post: &Post,
    st: &AppState,
    cx: &gpui_kit::App,
) -> AnyElement {
    let palette = cx.palette();
    let scale = cx.scale();
    let label = format!(
        "{} {}",
        post.reply_count,
        plural(post.reply_count, "reply", "replies")
    );
    let display = st.teammate_name_display().to_string();
    let mut repliers: Vec<String> = post
        .participants
        .iter()
        .map(|p| p.id.clone())
        .filter(|id| !id.is_empty())
        .collect();
    if repliers.is_empty() {
        if let Some(thread) = st.threads.get(post.thread_root()) {
            for reply in &thread.posts {
                if reply.id != post.id && !repliers.contains(&reply.user_id) {
                    repliers.push(reply.user_id.clone());
                }
            }
        }
    }
    repliers.retain(|id| id != &post.user_id);

    let mut faces = row().gap(rems(0.1875)).items_center();
    for user_id in repliers.iter().take(THREAD_FACES) {
        let name = st
            .users
            .get(user_id)
            .map(|u| u.display_name(&display))
            .unwrap_or_default();
        faces = faces.child(kit::avatar(ui, user_id, &name, 18.));
    }

    let root = post.thread_root().to_string();
    let chip_id = ElementId::Name(format!("replies-{}", post.id).into());
    let hover_bg = palette.secondary_container;
    let hover_fg = palette.on_secondary_container;
    row()
        .pt(scale.space_xs)
        .child(
            row()
                .id(chip_id)
                .flex_none()
                .h(rems(1.75))
                .px(scale.space_s)
                .gap(scale.space_xs)
                .items_center()
                .rounded_full()
                .bg(palette.surface_container)
                .text_color(palette.primary)
                .cursor_pointer()
                .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
                .when(!repliers.is_empty(), |chip| chip.child(faces))
                .child(
                    div()
                        .text_size(scale.small)
                        .font_weight(FontWeight::MEDIUM)
                        .child(label),
                )
                .child(Icon::new(Lucide::ChevronRight).xsmall())
                .on_click(
                    ui.click(move |ui, cx| ui.dispatch(Action::OpenThread(root.clone()), cx)),
                ),
        )
        .into_any_element()
}
