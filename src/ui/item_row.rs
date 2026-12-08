//! One clipboard item in a list: its time, its content and its actions
//! (shown on hover on the desktops; a long press opens them on a phone).

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::model::{ClipboardItem, ContentType, shortcut_label, time_label};

use super::icons::{Icon, icon};
use super::mobile::is_touch;
use super::state::AppState;
use super::widgets::{copied_color, icon_button, muted, star_color};

/// Where a row sits: in the main list (keyboard focus, shortcuts) or in
/// the archive.
#[derive(Clone, Copy)]
pub enum RowPlace {
    Main(Memo<usize>),
    Archive,
}

/// The row of `item` (`None` while a recycled cell has none).
pub fn item_row(
    state: AppState,
    item: Memo<Option<ClipboardItem>>,
    place: RowPlace,
) -> impl IntoElement {
    let id = move || item.with(|i| i.as_ref().map_or(-1, |i| i.id));
    let index = move || match place {
        RowPlace::Main(index) => Some(index.get()),
        RowPlace::Archive => None,
    };
    let touch = is_touch();
    // The keyboard's selection: a phone has none to show.
    let focused = move || !touch && index().is_some_and(|i| i == state.focused.get());
    let copied = move || state.copied.get() == Some(id());
    let hovered = move || state.hovered.get() == Some(id());

    let row = view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .min_h(px(50.0))
        .px(px(16.0))
        .py(px(8.0))
        .cursor_pointer()
        .bg(move || {
            if copied() {
                copied_color()
            } else if focused() || hovered() {
                theme().accent
            } else {
                // Clear: the desktop's aurora shows through.
                theme().background.opacity(0.0)
            }
        })
        .transition_colors()
        .on_press(move || state.copy(id(), false))
        .on_mouse_enter(move |_: &MouseEvent| {
            state.hovered.set(Some(id()));
            if let Some(i) = index() {
                state.focused.set(i);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if state.hovered.get() == Some(id()) {
                state.hovered.set(None);
            }
        })
        .child(meta_column(state, item, index, touch))
        .child(content(state, item))
        .child(actions(state, item, copied, hovered));
    if touch {
        // A long press opens the item's actions; a phone has no hover.
        row.on_long_press(move || {
            if let Some(i) = item.get() {
                show_actions(state, i);
            }
        })
        .into_element()
    } else {
        row.into_element()
    }
}

/// What an action in an item's sheet reports.
#[derive(Clone, Copy)]
enum ItemAction {
    Copy,
    Note,
    Favorite,
    Delete,
}

impl ItemAction {
    const ALL: [Self; 4] = [Self::Copy, Self::Note, Self::Favorite, Self::Delete];

    fn id(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Note => "note",
            Self::Favorite => "favorite",
            Self::Delete => "delete",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }

    fn run(self, state: AppState, item: &ClipboardItem) {
        match self {
            Self::Copy => state.copy(item.id, false),
            Self::Note => state.open_note(item),
            Self::Favorite => state.toggle_favorite(item),
            Self::Delete => state.delete(item.id),
        }
    }
}

/// `item`'s actions in the system's action sheet (UIAlertController's
/// sheet, a list dialog on Android): 删除 in red, 取消 apart.
fn show_actions(state: AppState, item: ClipboardItem) {
    let favorite = if item.is_favorite {
        "取消收藏"
    } else {
        "收藏"
    };
    let answer = nsh_base::alert_dialog()
        .action(ItemAction::Copy.id(), "复制")
        .action(ItemAction::Note.id(), "备注")
        .action(ItemAction::Favorite.id(), favorite)
        .destructive(ItemAction::Delete.id(), "删除")
        .cancel("cancel", "取消")
        .action_sheet()
        .show();
    spawn(async move {
        match answer.await {
            Ok(r) => {
                if let Some(action) = r.action.as_deref().and_then(ItemAction::from_id) {
                    action.run(state, &item);
                }
            }
            Err(e) => log::error!("cannot show the item's actions: {e}"),
        }
    });
}

/// The time, and the shortcut of the first nine rows (desktops).
fn meta_column(
    _state: AppState,
    item: Memo<Option<ClipboardItem>>,
    index: impl Fn() -> Option<usize> + Copy + 'static,
    touch: bool,
) -> impl IntoElement {
    view()
        .w(px(40.0))
        .items_center()
        .gap(px(2.0))
        .child(
            text(move || {
                item.with(|i| {
                    i.as_ref()
                        .map(|i| time_label(&i.created_at).to_owned())
                        .unwrap_or_default()
                })
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(muted),
        )
        .child(
            text(move || match index() {
                Some(i) if i < 9 && !touch => shortcut_label(i + 1, apple_keys()),
                _ => String::new(),
            })
            .text_size(px(10.0))
            .text_color(move || theme().muted_foreground.opacity(0.7)),
        )
}

/// The text or the thumbnail, and the note.
fn content(state: AppState, item: Memo<Option<ClipboardItem>>) -> impl IntoElement {
    let kind = move || item.with(|i| i.as_ref().map(|i| i.content_type));
    let note = move || {
        item.with(|i| {
            i.as_ref()
                .and_then(|i| i.note_text().map(str::to_owned))
                .unwrap_or_default()
        })
    };
    view()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(3.0))
        .child(
            when(
                move || kind() == Some(ContentType::Image),
                move || {
                    let thumbnail =
                        move || item.with(|i| i.as_ref().and_then(|i| i.thumbnail.clone()));
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            image(move || thumbnail().unwrap_or_default())
                                .w(px(64.0))
                                .h(px(40.0))
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(move || theme().border)
                                .object_fit(ResizeMode::Cover)
                                .cursor(Cursor::ZoomIn)
                                .tooltip(super::widgets::hint("查看大图"))
                                .on_press(move || {
                                    if let Some(i) = item.get() {
                                        state.preview_image(i.id, i.thumbnail);
                                    }
                                }),
                        )
                        .child(text("图片").text_xs().text_color(muted))
                },
            )
            .otherwise(move || {
                text(move || {
                    item.with(|i| {
                        i.as_ref()
                            .and_then(|i| i.text_preview.as_deref())
                            .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
                            .unwrap_or_default()
                    })
                })
                .text_sm()
                .number_of_lines(1)
                .text_color(move || theme().foreground)
            }),
        )
        .child(when(
            move || !note().is_empty(),
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(icon(Icon::Edit, 10.0).text_color(move || theme().primary))
                    .child(
                        text(note)
                            .text_xs()
                            .number_of_lines(1)
                            .text_color(move || theme().primary),
                    )
            },
        ))
}

/// Edit, favorite and delete while hovered; a check once copied; a star on
/// a favorite otherwise.
fn actions(
    state: AppState,
    item: Memo<Option<ClipboardItem>>,
    copied: impl Fn() -> bool + Copy + 'static,
    hovered: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let favorite = move || item.with(|i| i.as_ref().is_some_and(|i| i.is_favorite));
    let has_note = move || item.with(|i| i.as_ref().is_some_and(|i| i.note_text().is_some()));
    let with_item = move |f: fn(AppState, &ClipboardItem)| {
        move || {
            if let Some(i) = item.get() {
                f(state, &i);
            }
        }
    };
    view()
        .w(px(92.0))
        .flex_row()
        .items_center()
        .justify_end()
        .gap(px(2.0))
        .child(
            when(copied, move || {
                icon(Icon::Check, 18.0).text_color(move || theme().primary)
            })
            .otherwise(move || {
                when(hovered, move || {
                    view()
                        .flex_row()
                        .gap(px(2.0))
                        .child(icon_button(
                            Icon::Edit,
                            "备注",
                            move || if has_note() { theme().primary } else { muted() },
                            with_item(|s, i| s.open_note(i)),
                        ))
                        .child(
                            when(favorite, move || {
                                icon_button(
                                    Icon::StarFilled,
                                    "取消收藏",
                                    star_color,
                                    with_item(|s, i| s.toggle_favorite(i)),
                                )
                            })
                            .otherwise(move || {
                                icon_button(
                                    Icon::Star,
                                    "收藏",
                                    muted,
                                    with_item(|s, i| s.toggle_favorite(i)),
                                )
                            }),
                        )
                        .child(icon_button(
                            Icon::Trash,
                            "删除",
                            muted,
                            with_item(|s, i| s.delete(i.id)),
                        ))
                })
                .otherwise(move || {
                    when(favorite, move || {
                        view()
                            .pr(px(6.0))
                            .child(icon(Icon::StarFilled, 14.0).text_color(star_color))
                    })
                })
            }),
        )
}
