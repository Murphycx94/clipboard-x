//! The app's UI: one window with the history, the archive and the settings.

mod archive;
mod dialogs;
mod effects;
mod foreground;
mod header;
mod icons;
mod item_row;
mod keys;
mod main_panel;
mod mobile;
mod settings;
mod state;
mod update;
mod vault;
mod widgets;

use nsh_base::{nav_page, nav_stack, theme};
use nsh_core::Size;
use nsh_core::element::desktop::window;
use nsh_core::platform::Idiom;
use nsh_core::prelude::*;

use crate::services::services;

use state::Tab;
pub use state::{AppState, Page};

/// The application's root component.
#[component]
pub fn App() -> impl IntoElement {
    crate::startup();
    let state = AppState::new();
    let touch = mobile::is_touch();
    if touch {
        foreground::follow_lifecycle();
        // No desktop host here to do it for its window.
        if let Err(e) = services().apply_capture_protection() {
            log::error!("cannot hide the window from screen captures: {e}");
        }
    } else {
        services().start_capture();
        keys::bind(state);
    }
    services().start_sync_worker();
    state.reload();
    state.apply_theme();
    state.watch_services();
    state.watch_updates();

    let root = view()
        .flex_1()
        .bg(move || theme().background)
        .text_color(move || theme().foreground);
    let root = if touch {
        root.child(phone_pages(state)).child(mobile::tab_bar(state))
    } else {
        // Behind everything, in the room the bars and lists leave clear.
        root.child(effects::aurora())
            .child(header::header(state))
            .child(storage_banner())
            .child(desktop_pages(state))
            .child(keys::list_keys(state))
    };
    root.child(widgets::toast_layer(state))
        .child(dialogs::dialogs(state))
}

/// The window [`AppWindow`] opens: the panel's size.
const WINDOW_SIZE: (f32, f32) = (420.0, 600.0);

/// [`App`] in a window of its own, for NSH's standard desktop runner
/// (`nsh run`, Linux): it shows only the windows an app declares (window
/// model v2), not the root's view. The macOS and Windows panels embed
/// [`App`] in their own window instead. Off the desktops it is [`App`].
#[component]
pub fn AppWindow() -> impl IntoElement {
    let app = || App::element(()).into_element();
    if !os().is_desktop() || idiom() == Idiom::Terminal {
        return app();
    }
    window()
        .id("main")
        .title("ClipboardX")
        .default_size(Size::new(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)))
        .content(app)
        .into_element()
}

fn storage_banner() -> impl IntoElement {
    when(
        || services().storage_failure().is_some(),
        widgets::storage_banner,
    )
}

/// The desktop's pages, one at a time under the app's header.
fn desktop_pages(state: AppState) -> impl IntoElement {
    let page_is = move |page: Page| move || state.page.get() == page;
    view()
        .flex_1()
        .min_h(px(0.0))
        .child(when(page_is(Page::Main), move || {
            main_panel::main_panel(state)
        }))
        .child(when(page_is(Page::Archive), move || {
            archive::archive_page(state)
        }))
        .child(when(page_is(Page::Settings), move || {
            settings::settings_page(state)
        }))
        .child(when(page_is(Page::Vault), move || vault::vault_page(state)))
}

/// A phone's pages in the system's navigation stack: the tab's page at the
/// root under the system header, the archive pushed over the history (the
/// header's back button, iOS's swipe back and Android's predictive back pop
/// it).
fn phone_pages(state: AppState) -> impl IntoElement {
    let page = move || state.page.get();
    // What a page shows: below the system header, not under it.
    let content = || view().flex_1().min_h(px(0.0)).pt_safe_area();
    let root = nav_page()
        .key("root")
        .title(move || mobile::title(page(), state.tab.get()))
        .header_back_title("历史")
        .header_right(when(
            move || page() == Page::Main && state.tab.get() == Tab::History,
            move || mobile::archive_button(state),
        ))
        .child(
            content()
                .child(storage_banner())
                // The history stays under the archive pushed over it.
                .child(when(
                    move || matches!(page(), Page::Main | Page::Archive),
                    move || main_panel::main_panel(state),
                ))
                .child(when(
                    move || page() == Page::Settings,
                    move || settings::settings_page(state),
                ))
                .child(when(
                    move || page() == Page::Vault,
                    move || vault::vault_page(state),
                )),
        );
    nav_stack().flex_1().child(root).child(when(
        move || page() == Page::Archive,
        move || {
            nav_page()
                .key("archive")
                .title("历史归档")
                .on_dismiss(move |_: &()| state.page.set(Page::Main))
                .child(content().child(archive::archive_page(state)))
        },
    ))
}
