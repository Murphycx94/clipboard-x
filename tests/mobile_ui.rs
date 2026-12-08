//! The app on a phone, headless as Android: the clipboard is recorded when
//! the app comes to the foreground, the desktop's shortcuts and window
//! controls are gone, and a long press on an item opens its actions.

use std::time::Duration;

use clipboardx::services::DATA_DIR_ENV;
use clipboardx::vault::keychain::NO_KEYCHAIN_ENV;
use nsh_core::DialogButtonStyle;
use nsh_core::geometry::{Points, Size};
use nsh_core::platform::{Idiom, Lifecycle, Os};
use nsh_engine::EngineConfig;
use nsh_testing::{DialogAnswer, Headless};

mod common;
use common::wait;

const VIEWPORT_HEIGHT: f32 = 900.0;
const AWAY: Duration = Duration::from_millis(400);
const LONG_PRESS_TRIES: usize = 3;

fn start_phone() -> Headless {
    let mut config = EngineConfig::new(clipboardx::root());
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.viewport = Size {
        width: Points(412.0),
        height: Points(VIEWPORT_HEIGHT),
    };
    let mut app = Headless::start(config).expect("engine starts");
    app.first_render().expect("first render");
    app
}

/// The user switches to another app, copies `text` there and comes back.
fn copy_elsewhere(app: &mut Headless, text: &str) {
    app.set_environment("to the background", |e| {
        e.lifecycle = Lifecycle::Background;
    })
    .unwrap();
    // Away longer than the app's lifecycle check takes to see it.
    std::thread::sleep(AWAY);
    app.settle();
    app.set_clipboard(Some(text.to_owned()));
    app.set_environment("back to the foreground", |e| {
        e.lifecycle = Lifecycle::Active;
    })
    .unwrap();
}

/// Long-presses `item` until the system's action sheet shows its actions,
/// then chooses `action`: a press that lands while the list redraws (an
/// item just recorded) is dropped, as on a phone.
fn choose_action(app: &mut Headless, item: &str, action: &str) {
    app.answer_dialogs_myself();
    for _ in 0..LONG_PRESS_TRIES {
        app.long_press(item).unwrap();
        let Some(sheet) = app.pending_dialog() else {
            continue;
        };
        assert!(sheet.sheet, "{sheet:?}");
        let role = |text: &str| {
            sheet
                .buttons
                .iter()
                .find(|b| b.text == text)
                .map(|b| b.style)
        };
        assert_eq!(
            role("删除"),
            Some(DialogButtonStyle::Destructive),
            "{sheet:?}"
        );
        assert_eq!(role("取消"), Some(DialogButtonStyle::Cancel), "{sheet:?}");
        assert!(role(action).is_some(), "no {action:?} in {sheet:?}");
        app.answer_dialog(DialogAnswer::Press(action.into()))
            .unwrap();
        return;
    }
    panic!(
        "long-pressing {item:?} never showed its actions: {:?}",
        app.screen().texts()
    );
}

#[test]
fn a_phone_records_on_return_and_acts_on_long_press() {
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: set before any thread of this test binary reads them. The
    // clipboard is the headless one: capture stays on.
    unsafe {
        std::env::set_var(DATA_DIR_ENV, dir.path());
        std::env::set_var(clipboardx::updater::NO_UPDATE_CHECK_ENV, "1");
        std::env::set_var(NO_KEYCHAIN_ENV, "1");
    }
    let mut app = start_phone();

    // Comes forward: what was copied elsewhere is recorded.
    copy_elsewhere(&mut app, "copied in another app");
    wait(&mut app, "copied in another app");
    // The same clipboard again is not a new item.
    copy_elsewhere(&mut app, "copied in another app");
    app.settle();
    let count = app
        .screen()
        .texts()
        .iter()
        .filter(|t| **t == "copied in another app")
        .count();
    assert_eq!(count, 1, "{:?}", app.screen().texts());

    // No desktop parts: shortcuts, the segmented tabs (the system tab bar
    // switches pages), the window's close button.
    let texts = app.screen().texts();
    assert!(!texts.iter().any(|t| t.contains("Ctrl+Shift")), "{texts:?}");
    assert!(!app.screen().shows("今日历史"), "{texts:?}");
    assert!(!app.screen().shows("ClipboardX"), "{texts:?}");
    assert!(app.press("label:关闭 (Esc)").is_err());

    // The history's header opens the archive on the system's stack; the
    // system's back goes back (no back button of the app's).
    app.press("label:历史归档").unwrap();
    wait(&mut app, "暂无历史记录");
    assert!(app.press("label:返回历史").is_err());
    app.back().unwrap();
    app.wait_for_gone("暂无历史记录", common::SLOW).unwrap();
    wait(&mut app, "copied in another app");

    // A long press opens the item's actions: favorite it, then delete it.
    // The second sheet offers 取消收藏: the first one's 收藏 took.
    choose_action(&mut app, "copied in another app", "收藏");
    choose_action(&mut app, "copied in another app", "取消收藏");
    choose_action(&mut app, "copied in another app", "删除");
    app.wait_for_gone("copied in another app", common::SLOW)
        .unwrap();

    // A dialog moves up out of the software keyboard's way.
    copy_elsewhere(&mut app, "with a note");
    wait(&mut app, "with a note");
    choose_action(&mut app, "with a note", "备注");
    wait(&mut app, "输入备注内容…");
    let keyboard = 380.0;
    app.set_environment("the keyboard shows", |e| {
        e.keyboard_height = Points(keyboard);
    })
    .unwrap();
    app.settle();
    let save = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "保存"))
        .expect("the save button");
    assert!(
        save.bounds.bottom().0 <= VIEWPORT_HEIGHT - keyboard,
        "保存 at {:?} is under the keyboard",
        save.bounds
    );
}
