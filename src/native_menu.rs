use crate::store::Appearance;
use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem, NSPasteboard, NSPasteboardTypeString,
};
use objc2_foundation::{MainThreadMarker, NSObject, NSObjectProtocol, NSString};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(isize)]
pub enum Action {
    Add = 1,
    Manage,
    Pause,
    Reconnect,
    ShowAll,
    AutoLayout,
    OneColumn,
    TwoColumns,
    ThreeColumns,
    Automatic,
    Light,
    Dark,
    Fullscreen,
    Help,
    Samples,
    Quit,
    Close,
    Minimize,
    Copy,
    Cut,
    Paste,
    SelectAll,
}
impl Action {
    fn from_tag(tag: isize) -> Option<Self> {
        [
            Self::Add,
            Self::Manage,
            Self::Pause,
            Self::Reconnect,
            Self::ShowAll,
            Self::AutoLayout,
            Self::OneColumn,
            Self::TwoColumns,
            Self::ThreeColumns,
            Self::Automatic,
            Self::Light,
            Self::Dark,
            Self::Fullscreen,
            Self::Help,
            Self::Samples,
            Self::Quit,
            Self::Close,
            Self::Minimize,
            Self::Copy,
            Self::Cut,
            Self::Paste,
            Self::SelectAll,
        ]
        .into_iter()
        .find(|a| *a as isize == tag)
    }
}
thread_local! { static ACTIONS: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) }; }

define_class!(
    // NSObject has no additional subclass invariants; AppKit owns all calls on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    struct MenuTarget;
    unsafe impl NSObjectProtocol for MenuTarget {}
    impl MenuTarget {
        #[unsafe(method(qwertiMenuAction:))]
        fn menu_action(&self, sender: &NSMenuItem) {
            if let Some(action) = Action::from_tag(sender.tag()) {
                ACTIONS.with(|queue| queue.borrow_mut().push(action));
            }
        }
    }
);

pub struct NativeMenu {
    _target: Retained<MenuTarget>,
    items: Vec<(Action, Retained<NSMenuItem>)>,
}
impl NativeMenu {
    pub fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("Mac menus require the main thread");
        let target: Retained<MenuTarget> = unsafe { msg_send![MenuTarget::alloc(mtm), init] };
        let mut result = Self {
            _target: target,
            items: Vec::new(),
        };
        let bar = NSMenu::new(mtm);
        let app = result.submenu(&bar, "Qwerti Viewer");
        result.standard(
            &app,
            "Hide Qwerti Viewer",
            "h",
            sel!(hide:),
            NSEventModifierFlags::Command,
        );
        result.standard(
            &app,
            "Hide Others",
            "h",
            sel!(hideOtherApplications:),
            NSEventModifierFlags::Command | NSEventModifierFlags::Option,
        );
        result.standard(
            &app,
            "Show All",
            "",
            sel!(unhideAllApplications:),
            NSEventModifierFlags::empty(),
        );
        app.addItem(&NSMenuItem::separatorItem(mtm));
        result.add(&app, "Quit Qwerti Viewer", "q", Action::Quit);
        let cameras = result.submenu(&bar, "Cameras");
        result.add(&cameras, "Add Camera…", "n", Action::Add);
        result.add(&cameras, "Manage Cameras…", ",", Action::Manage);
        cameras.addItem(&NSMenuItem::separatorItem(mtm));
        result.add(&cameras, "Pause All", "p", Action::Pause);
        result.add(&cameras, "Reconnect All", "r", Action::Reconnect);
        let edit = result.submenu(&bar, "Edit");
        for (title, key, action) in [
            ("Cut", "x", Action::Cut),
            ("Copy", "c", Action::Copy),
            ("Paste", "v", Action::Paste),
            ("Select All", "a", Action::SelectAll),
        ] {
            result.add(&edit, title, key, action);
        }
        let view = result.submenu(&bar, "View");
        result.add(&view, "Show All Cameras", "0", Action::ShowAll);
        let layout = result.submenu(&view, "Layout");
        for (title, key, action) in [
            ("Automatic", "", Action::AutoLayout),
            ("One Column", "1", Action::OneColumn),
            ("Two Columns", "2", Action::TwoColumns),
            ("Three Columns", "3", Action::ThreeColumns),
        ] {
            result.add(&layout, title, key, action);
        }
        let appearance = result.submenu(&view, "Appearance");
        for (title, action) in [
            ("Automatic (System)", Action::Automatic),
            ("Light", Action::Light),
            ("Dark", Action::Dark),
        ] {
            result.add(&appearance, title, "", action);
        }
        view.addItem(&NSMenuItem::separatorItem(mtm));
        let fullscreen = result.add(&view, "Enter Full Screen", "f", Action::Fullscreen);
        fullscreen.setKeyEquivalentModifierMask(
            NSEventModifierFlags::Command | NSEventModifierFlags::Control,
        );
        let window = result.submenu(&bar, "Window");
        result.add(&window, "Minimize", "m", Action::Minimize);
        result.add(&window, "Close", "w", Action::Close);
        let help = result.submenu(&bar, "Help");
        result.add(&help, "Connection Help", "", Action::Help);
        result.add(&help, "Show Sample Cameras", "", Action::Samples);
        NSApplication::sharedApplication(mtm).setMainMenu(Some(&bar));
        result
    }
    fn submenu(&self, parent: &NSMenu, title: &str) -> Retained<NSMenu> {
        let mtm = MainThreadMarker::new().unwrap();
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        menu.setAutoenablesItems(false);
        let item = NSMenuItem::new(mtm);
        item.setTitle(&NSString::from_str(title));
        item.setSubmenu(Some(&menu));
        parent.addItem(&item);
        menu
    }
    fn add(
        &mut self,
        parent: &NSMenu,
        title: &str,
        key: &str,
        action: Action,
    ) -> Retained<NSMenuItem> {
        let mtm = MainThreadMarker::new().unwrap();
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(sel!(qwertiMenuAction:)),
                &NSString::from_str(key),
            )
        };
        // The retained MenuTarget lives as long as this menu's callbacks, and implements this selector.
        unsafe {
            item.setTarget(Some(&self._target));
        }
        item.setTag(action as isize);
        item.setKeyEquivalentModifierMask(NSEventModifierFlags::Command);
        parent.addItem(&item);
        self.items.push((action, item.clone()));
        item
    }
    fn standard(
        &self,
        parent: &NSMenu,
        title: &str,
        key: &str,
        selector: objc2::runtime::Sel,
        modifiers: NSEventModifierFlags,
    ) {
        let mtm = MainThreadMarker::new().unwrap();
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(selector),
                &NSString::from_str(key),
            )
        };
        item.setKeyEquivalentModifierMask(modifiers);
        parent.addItem(&item);
    }
    pub fn sync(
        &self,
        paused: bool,
        fullscreen: bool,
        appearance: Appearance,
        columns: usize,
        demo: bool,
    ) {
        for (action, item) in &self.items {
            let checked = match action {
                Action::Automatic => appearance == Appearance::Automatic,
                Action::Light => appearance == Appearance::Light,
                Action::Dark => appearance == Appearance::Dark,
                Action::AutoLayout => columns == 0,
                Action::OneColumn => columns == 1,
                Action::TwoColumns => columns == 2,
                Action::ThreeColumns => columns == 3,
                Action::Samples => demo,
                _ => false,
            };
            item.setState(if checked { 1 } else { 0 });
            if *action == Action::Pause {
                item.setTitle(&NSString::from_str(if paused {
                    "Resume All"
                } else {
                    "Pause All"
                }));
            }
            if *action == Action::Fullscreen {
                item.setTitle(&NSString::from_str(if fullscreen {
                    "Exit Full Screen"
                } else {
                    "Enter Full Screen"
                }));
            }
        }
    }
    pub fn drain() -> Vec<Action> {
        ACTIONS.with(|queue| std::mem::take(&mut *queue.borrow_mut()))
    }
    pub fn clipboard_text() -> Option<String> {
        let board = NSPasteboard::generalPasteboard();
        unsafe { board.stringForType(NSPasteboardTypeString) }.map(|s| s.to_string())
    }
    pub fn perform_for_check(&self, action: Action) {
        if let Some((_, item)) = self.items.iter().find(|(a, _)| *a == action) {
            let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
            // Exercise the same AppKit target/action route as a real menu selection.
            assert!(unsafe {
                app.sendAction_to_from(sel!(qwertiMenuAction:), Some(&self._target), Some(item))
            });
        }
    }
}
