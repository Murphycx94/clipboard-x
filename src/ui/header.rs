//! The desktop's bar at the top of its frameless panel: the app's name, its
//! pages and the window's close button, and where the window is dragged.
//! A phone has the system's header and tab bar instead.

use nsh_base::{theme, tooltip};
use nsh_core::prelude::*;

use super::effects::{glass, magnetic};
use super::icons::{Icon, icon};
use super::state::{AppState, Page};
use super::update::{button_label, release_hint, updating};
use super::widgets::{Tone, icon_button, muted, text_button};

pub fn header(state: AppState) -> impl IntoElement {
    glass(view())
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(46.0))
        .pl(px(16.0))
        .pr(px(10.0))
        .border_b_1()
        .border_color(move || theme().border)
        .window_drag(true)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .on_press(move || state.page.set(Page::Main))
                .child(
                    view()
                        .size(px(22.0))
                        .rounded(px(6.0))
                        .items_center()
                        .justify_center()
                        .bg(move || theme().primary)
                        .child(
                            icon(Icon::Logo, 14.0).text_color(move || theme().primary_foreground),
                        ),
                )
                .child(
                    text("ClipboardX")
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text(move || match state.page.get() {
                        Page::Main => "",
                        Page::Archive => "· 历史归档",
                        Page::Settings => "· 设置",
                        Page::Vault => "· 密码本",
                    })
                    .text_sm()
                    .text_color(muted),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(when(
                    move || state.release.with(Option::is_some),
                    move || update_button(state),
                ))
                .child(page_buttons(state)),
        )
}

/// 更新, once a check found a newer version (as VS Code's): it downloads
/// the version, installs it and restarts, showing how far it is.
fn update_button(state: AppState) -> impl IntoElement {
    view()
        .window_drag(false)
        .tooltip(
            tooltip()
                .rounded(px(6.0))
                .bg(move || theme().foreground)
                .px(px(8.0))
                .py(px(4.0))
                .max_w(px(260.0))
                .child(
                    text(move || {
                        state
                            .release
                            .with(|r| r.as_ref().map(release_hint))
                            .unwrap_or_default()
                    })
                    .text_xs()
                    .text_color(move || theme().background),
                ),
        )
        .child(
            text_button(
                move || button_label(state, false),
                Tone::Primary,
                move || state.start_update(),
            )
            .accessibility_label("更新")
            .h(px(24.0))
            .px(px(10.0))
            .rounded(px(6.0))
            .disabled(move || updating(state)),
        )
}

/// The desktop's page buttons and the window's close button.
fn page_buttons(state: AppState) -> impl IntoElement {
    let page_tint = move |page: Page| {
        move || {
            if state.page.get() == page {
                theme().primary
            } else {
                muted()
            }
        }
    };
    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .window_drag(false)
        .child(magnetic(icon_button(
            Icon::Key,
            "密码本",
            page_tint(Page::Vault),
            move || state.toggle_page(Page::Vault),
        )))
        .child(magnetic(icon_button(
            Icon::Archive,
            "历史归档",
            page_tint(Page::Archive),
            move || state.toggle_page(Page::Archive),
        )))
        .child(magnetic(icon_button(
            Icon::Settings,
            "设置",
            page_tint(Page::Settings),
            move || state.toggle_page(Page::Settings),
        )))
        .child(magnetic(icon_button(
            Icon::Close,
            "关闭 (Esc)",
            muted,
            move || state.close_window(),
        )))
}
