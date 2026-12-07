use std::rc::Rc;

use fiber::{Command, Folder, Folders, IconName, ItemActions};
use gpui_kit::{App, SharedString};
use mattermost_api::models::CategoryType;

use super::row_action::RowAction;
use super::switcher::switcher;
use super::tab_swipe::turned;
use crate::state::AppState;
use crate::ui::kit::Lucide;
use crate::ui::{Action, Ui};

/// What a folder's tab has to show besides its name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Waiting {
    /// Mentions in the folder's conversations, muted ones included: being
    /// named is what muting does not silence.
    pub(super) mentions: i64,
    /// Whether anything else in it is unread and not muted.
    pub(super) unread: bool,
}

/// What is waiting in a set of conversations. Asked for every tab on every
/// frame the tabs are drawn in — a frame of scrolling the list under them
/// is one — so it is a walk and no more: nothing is sorted to be counted.
pub(super) fn waiting<'a>(
    st: &AppState,
    channels: impl Iterator<Item = &'a mattermost_api::models::Channel>,
) -> Waiting {
    let mut waiting = Waiting::default();
    for channel in channels {
        let unread = st.unread(&channel.id);
        waiting.mentions += unread.mentions;
        waiting.unread |= unread.is_unread() && !unread.muted;
    }
    waiting
}

/// Goes to the tab `step` places along from the one in front, in the order
/// they are drawn in: the inbox, every conversation, the folders. What a
/// swipe across the list does on a phone.
pub(crate) fn turn(ui: &Rc<Ui>, step: i32, cx: &mut App) {
    let folders: Vec<String> = {
        let st = ui.state.borrow();
        st.folders()
            .into_iter()
            .map(|folder| folder.id.clone())
            .collect()
    };
    let open = ui
        .channels
        .folder()
        .and_then(|id| folders.iter().position(|folder| *folder == id));
    let now = match (ui.channels.showing_inbox(), open) {
        (true, _) => 0,
        (false, None) => 1,
        (false, Some(folder)) => folder + 2,
    };
    let next = turned(now, step, folders.len() + 2);
    if next == now {
        return;
    }
    match next {
        0 => ui.dispatch(Action::OpenInbox, cx),
        1 => ui.channels.set_folder(None, cx),
        folder => ui.channels.set_folder(folders.get(folder - 2).cloned(), cx),
    }
}

const KEY_INBOX: &str = "__inbox__";
const KEY_ALL: &str = "__all__";

fn icon_for_category(kind: &CategoryType) -> IconName {
    match kind {
        CategoryType::Favorites => IconName::Star,
        CategoryType::DirectMessages => IconName::User,
        CategoryType::Channels => IconName::Folder,
        CategoryType::Custom | CategoryType::Managed | CategoryType::Other(_) => IconName::Folder,
    }
}

/// Builds the design system's [`Folders`] intent for the current session:
/// Inbox, All, and the server's sidebar categories in order. On desktop this
/// renders as a vertical scrollable Material 3 rail on the left; on a phone
/// [`Folders::strip`] renders the same flat list as horizontal filter chips.
pub(crate) fn build_folders(ui: &Rc<Ui>, cx: &App) -> Folders {
    let st = ui.state.borrow();
    let categories = st.folders();
    let inbox = ui.channels.showing_inbox();
    let open = ui
        .channels
        .folder()
        .filter(|id| categories.iter().any(|category| category.id == *id));

    let selected: SharedString = if inbox {
        KEY_INBOX.into()
    } else if let Some(id) = open {
        id.into()
    } else {
        KEY_ALL.into()
    };

    let inbox_count = st.inbox_waiting().max(0) as usize;
    let all_waiting = waiting(&st, st.chats());

    let mut folders = Folders::new("folders", selected)
        .strip_scroll(&ui.channels.tabs_scroll)
        .header(switcher(ui, cx))
        .folder(
            Folder::new(KEY_INBOX, "Inbox")
                .icon(Lucide::Inbox)
                .count(inbox_count, true),
        )
        .folder(
            Folder::new(KEY_ALL, "All")
                .icon(IconName::FolderOpen)
                .count(all_waiting.mentions.max(0) as usize, false)
                .unread(all_waiting.unread),
        );

    for category in categories {
        let w = waiting(&st, st.channels_of(category));
        let mut entry = Folder::new(category.id.clone(), category.display_name.clone())
            .icon(icon_for_category(&category.r#type))
            .count(w.mentions.max(0) as usize, false)
            .unread(w.unread);
        if category.r#type == CategoryType::Custom {
            let category_id = category.id.clone();
            let (rename, delete) = (category_id.clone(), category_id);
            let actions = ItemActions::new()
                .title(category.display_name.clone())
                .command(
                    Command::new("rename-folder", "Rename…").on_trigger(ui.run(move |ui, cx| {
                        ui.dispatch(Action::Row(rename.clone(), RowAction::RenameCategory), cx)
                    })),
                )
                .command(
                    Command::new("delete-folder", "Delete")
                        .destructive()
                        .on_trigger(ui.run(move |ui, cx| {
                            ui.dispatch(Action::Row(delete.clone(), RowAction::DeleteCategory), cx)
                        })),
                );
            entry = entry.actions(actions);
        }
        folders = folders.folder(entry);
    }

    let select_ui = ui.clone();
    folders.on_select(move |key, _, cx| match key.as_ref() {
        KEY_INBOX => {
            if !select_ui.channels.showing_inbox() {
                select_ui.dispatch(Action::OpenInbox, cx);
            }
        }
        KEY_ALL => select_ui.channels.set_folder(None, cx),
        id => select_ui.channels.set_folder(Some(id.to_owned()), cx),
    })
}
