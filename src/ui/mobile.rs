//! Phones (Android, iOS): the system tab bar in place of the desktop's
//! page buttons and history/favorites switch, the titles of the system
//! stack's pages, and which kind of device the UI is on. Decided by the running OS, not the build target, so the headless
//! tests can run the phone layout.

use nsh_base::{button, theme};
use nsh_core::mobile::{TabBarItem, tab_bar as system_tab_bar};
use nsh_core::platform::Os;
use nsh_core::prelude::*;

use super::icons::{Icon, icon};
use super::state::{AppState, Page, Tab};

/// Whether the UI is on a touch screen with the system's own navigation
/// (no hover, no global shortcuts, no window to close).
pub fn is_touch() -> bool {
    matches!(os(), Os::Android | Os::Ios)
}

/// What the system's confirmation of the user is called in the UI: Touch ID
/// on the Mac, Windows Hello on Windows, the fingerprint or face on a phone.
pub fn biometric() -> &'static str {
    biometric_on(os())
}

fn biometric_on(os: Os) -> &'static str {
    match os {
        Os::Android | Os::Ios => "指纹/面容",
        Os::Windows => "Windows Hello",
        Os::MacOs | Os::Linux | Os::Web => "Touch ID",
    }
}

/// What this device is called when it joins sync, until the user renames it.
pub fn device_name() -> &'static str {
    device_name_on(os())
}

fn device_name_on(os: Os) -> &'static str {
    match os {
        Os::Android => "我的手机",
        Os::Ios => "我的 iPhone",
        Os::MacOs => "我的 Mac",
        Os::Windows | Os::Linux | Os::Web => "我的电脑",
    }
}

/// What each tab of the bar shows, in order.
const TABS: [MobileTab; 4] = [
    MobileTab::History,
    MobileTab::Favorites,
    MobileTab::Vault,
    MobileTab::Settings,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MobileTab {
    History,
    Favorites,
    Vault,
    Settings,
}

impl MobileTab {
    fn title(self) -> &'static str {
        match self {
            MobileTab::History => "历史",
            MobileTab::Favorites => "收藏",
            MobileTab::Vault => "密码本",
            MobileTab::Settings => "设置",
        }
    }

    fn item(self) -> TabBarItem {
        TabBarItem::new(self.title()).icon(self.icon(os()))
    }

    /// The system's own icon on `os`: an SF Symbol on iOS, a drawable of
    /// Android's elsewhere.
    fn icon(self, os: Os) -> &'static str {
        let ios = os == Os::Ios;
        match self {
            MobileTab::History if ios => "clock",
            MobileTab::Favorites if ios => "star",
            MobileTab::Vault if ios => "lock",
            MobileTab::Settings if ios => "gearshape",
            MobileTab::History => "android:ic_menu_recent_history",
            MobileTab::Favorites => "android:btn_star_big_on",
            MobileTab::Vault => "android:ic_lock_lock",
            MobileTab::Settings => "android:ic_menu_preferences",
        }
    }

    /// The tab showing `page` (and the main page's `tab`): the archive is
    /// part of the history.
    fn of(page: Page, tab: Tab) -> MobileTab {
        match (page, tab) {
            (Page::Main, Tab::Favorites) => MobileTab::Favorites,
            (Page::Main | Page::Archive, _) => MobileTab::History,
            (Page::Vault, _) => MobileTab::Vault,
            (Page::Settings, _) => MobileTab::Settings,
        }
    }

    fn show(self, state: AppState) {
        match self {
            MobileTab::History => {
                state.page.set(Page::Main);
                state.set_tab(Tab::History);
            }
            MobileTab::Favorites => {
                state.page.set(Page::Main);
                state.set_tab(Tab::Favorites);
            }
            MobileTab::Vault => {
                state.page.set(Page::Vault);
                state.vault_shown();
            }
            MobileTab::Settings => state.page.set(Page::Settings),
        }
    }
}

/// The title of the stack's root page: its tab's, as the bar says it.
pub fn title(page: Page, tab: Tab) -> &'static str {
    MobileTab::of(page, tab).title()
}

/// The history page's header button to the archive, which the stack pushes.
pub fn archive_button(state: AppState) -> impl IntoElement {
    button()
        .on_press(move || state.page.set(Page::Archive))
        .accessibility_label("历史归档")
        .items_center()
        .justify_center()
        .size(px(40.0))
        .active(|s| s.opacity(0.6))
        .child(icon(Icon::Archive, 20.0).text_color(move || theme().primary))
}

/// The system's tab bar at the bottom.
pub fn tab_bar(state: AppState) -> impl IntoElement {
    let selected = move || {
        let shown = MobileTab::of(state.page.get(), state.tab.get());
        TABS.iter().position(|t| *t == shown).unwrap_or(0) as u32
    };
    system_tab_bar()
        .items(TABS.iter().map(|t| t.item()).collect::<Vec<_>>())
        .selected_index(selected)
        .on_change(move |index: &u32| {
            if let Some(tab) = TABS.get(*index as usize) {
                tab.show(state);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_selects_a_tab_that_shows_it_again() {
        for page in [Page::Main, Page::Archive, Page::Vault, Page::Settings] {
            for tab in [Tab::History, Tab::Favorites] {
                let shown = MobileTab::of(page, tab);
                assert!(TABS.contains(&shown));
            }
        }
        assert_eq!(
            MobileTab::of(Page::Archive, Tab::Favorites),
            MobileTab::History
        );
        assert_eq!(
            MobileTab::of(Page::Main, Tab::Favorites),
            MobileTab::Favorites
        );
    }

    #[test]
    fn the_users_confirmation_is_named_after_the_system() {
        assert_eq!(biometric_on(Os::MacOs), "Touch ID");
        assert_eq!(biometric_on(Os::Windows), "Windows Hello");
        assert_eq!(biometric_on(Os::Android), "指纹/面容");
        assert_eq!(biometric_on(Os::Ios), "指纹/面容");
    }

    #[test]
    fn a_new_device_is_named_after_what_it_is() {
        assert_eq!(device_name_on(Os::Android), "我的手机");
        assert_eq!(device_name_on(Os::Ios), "我的 iPhone");
        assert_eq!(device_name_on(Os::MacOs), "我的 Mac");
        assert_eq!(device_name_on(Os::Windows), "我的电脑");
    }

    #[test]
    fn each_tab_has_the_systems_own_icon() {
        for tab in TABS {
            assert!(!tab.icon(Os::Ios).contains(':'), "an SF Symbol: {tab:?}");
            assert!(tab.icon(Os::Android).starts_with("android:"), "{tab:?}");
        }
        assert_eq!(MobileTab::Settings.icon(Os::Ios), "gearshape");
    }
}
