use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(super) enum MenuAction {
    Open,
    Clone,
    Initialize,
    OpenRecent(PathBuf),
    Fetch,
    Pull,
    Push,
    Refresh,
    Settings,
    Quit,
    Focus,
    Workspace(usize),
    NewWindow,
}

#[derive(Clone, Copy)]
pub(super) struct NativeMenuState<'a> {
    pub(super) recent: &'a [PathBuf],
    pub(super) operation_running: bool,
    pub(super) repo_open: bool,
    pub(super) can_push: bool,
    pub(super) settings: &'a crate::settings_features::AppSettings,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod native {
    use super::MenuAction;
    use eframe::egui;
    use muda::{
        Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
        accelerator::{Accelerator, Code, Modifiers},
    };
    #[cfg(target_os = "windows")]
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver, Sender};

    pub struct NativeMenu {
        menu: Menu,
        entries: Vec<(MenuItem, MenuAction)>,
        recent: Vec<PathBuf>,
        attached: bool,
        event_tx: Sender<MenuEvent>,
        event_rx: Receiver<MenuEvent>,
        event_handler_set: bool,
    }

    impl Default for NativeMenu {
        fn default() -> Self {
            let (event_tx, event_rx) = mpsc::channel();
            let mut menu = Self {
                menu: Menu::new(),
                entries: Vec::new(),
                recent: Vec::new(),
                attached: false,
                event_tx,
                event_rx,
                event_handler_set: false,
            };
            menu.rebuild(&[]);
            menu
        }
    }

    impl NativeMenu {
        fn accelerator(key: Code) -> Option<Accelerator> {
            #[cfg(target_os = "macos")]
            let modifiers = Modifiers::META;
            #[cfg(target_os = "windows")]
            let modifiers = Modifiers::CONTROL;
            Some(Accelerator::new(modifiers, key))
        }

        fn push(
            submenu: &Submenu,
            entries: &mut Vec<(MenuItem, MenuAction)>,
            id: &str,
            label: &str,
            action: MenuAction,
            enabled: bool,
            accelerator: Option<Accelerator>,
        ) {
            let item = MenuItem::with_id(id, label, enabled, accelerator);
            let _ = submenu.append(&item);
            entries.push((item, action));
        }

        fn configured_accelerator(
            action: &MenuAction,
            settings: &crate::settings_features::AppSettings,
        ) -> Option<Accelerator> {
            let shortcut = settings.shortcut(match action {
                MenuAction::Open => crate::settings_features::ShortcutAction::OpenRepository,
                MenuAction::Refresh => crate::settings_features::ShortcutAction::Refresh,
                MenuAction::Focus => crate::settings_features::ShortcutAction::ToggleFocus,
                MenuAction::Quit => crate::settings_features::ShortcutAction::Quit,
                _ => return None,
            });
            let key = match shortcut.logical_key {
                egui::Key::A => Code::KeyA,
                egui::Key::B => Code::KeyB,
                egui::Key::C => Code::KeyC,
                egui::Key::D => Code::KeyD,
                egui::Key::E => Code::KeyE,
                egui::Key::F => Code::KeyF,
                egui::Key::G => Code::KeyG,
                egui::Key::H => Code::KeyH,
                egui::Key::I => Code::KeyI,
                egui::Key::J => Code::KeyJ,
                egui::Key::K => Code::KeyK,
                egui::Key::L => Code::KeyL,
                egui::Key::M => Code::KeyM,
                egui::Key::N => Code::KeyN,
                egui::Key::O => Code::KeyO,
                egui::Key::P => Code::KeyP,
                egui::Key::Q => Code::KeyQ,
                egui::Key::R => Code::KeyR,
                egui::Key::S => Code::KeyS,
                egui::Key::T => Code::KeyT,
                egui::Key::U => Code::KeyU,
                egui::Key::V => Code::KeyV,
                egui::Key::W => Code::KeyW,
                egui::Key::X => Code::KeyX,
                egui::Key::Y => Code::KeyY,
                egui::Key::Z => Code::KeyZ,
                egui::Key::F1 => Code::F1,
                egui::Key::F2 => Code::F2,
                egui::Key::F3 => Code::F3,
                egui::Key::F4 => Code::F4,
                egui::Key::F5 => Code::F5,
                egui::Key::F6 => Code::F6,
                egui::Key::F7 => Code::F7,
                egui::Key::F8 => Code::F8,
                egui::Key::F9 => Code::F9,
                egui::Key::F10 => Code::F10,
                egui::Key::F11 => Code::F11,
                egui::Key::F12 => Code::F12,
                egui::Key::Tab => Code::Tab,
                egui::Key::Escape => Code::Escape,
                egui::Key::Comma => Code::Comma,
                egui::Key::Period => Code::Period,
                egui::Key::Slash => Code::Slash,
                egui::Key::Minus => Code::Minus,
                egui::Key::Equals => Code::Equal,
                egui::Key::Space => Code::Space,
                _ => return None,
            };
            let mut modifiers = Modifiers::empty();
            if shortcut.modifiers.shift {
                modifiers |= Modifiers::SHIFT;
            }
            if shortcut.modifiers.alt {
                modifiers |= Modifiers::ALT;
            }
            #[cfg(target_os = "macos")]
            if shortcut.modifiers.command {
                modifiers |= Modifiers::META;
            } else if shortcut.modifiers.ctrl {
                modifiers |= Modifiers::CONTROL;
            }
            #[cfg(target_os = "windows")]
            if shortcut.modifiers.command || shortcut.modifiers.ctrl {
                modifiers |= Modifiers::CONTROL;
            }
            Some(Accelerator::new(modifiers, key))
        }

        fn rebuild(&mut self, recent: &[PathBuf]) {
            self.entries.clear();
            let mut top = Vec::<Submenu>::new();

            #[cfg(target_os = "macos")]
            {
                let app = Submenu::new("grit", true);
                Self::push(
                    &app,
                    &mut self.entries,
                    "settings",
                    "Settings…",
                    MenuAction::Settings,
                    true,
                    Some(Self::accelerator(Code::Comma).unwrap()),
                );
                let _ = app.append(&PredefinedMenuItem::separator());
                let _ = app.append(&PredefinedMenuItem::hide(None));
                let _ = app.append(&PredefinedMenuItem::hide_others(None));
                let _ = app.append(&PredefinedMenuItem::show_all(None));
                let _ = app.append(&PredefinedMenuItem::separator());
                Self::push(
                    &app,
                    &mut self.entries,
                    "quit",
                    "Quit grit",
                    MenuAction::Quit,
                    true,
                    Some(Self::accelerator(Code::KeyQ).unwrap()),
                );
                top.push(app);
            }

            let file = Submenu::new("File", true);
            Self::push(
                &file,
                &mut self.entries,
                "open",
                "Open Repository…",
                MenuAction::Open,
                true,
                Some(Self::accelerator(Code::KeyO).unwrap()),
            );
            Self::push(
                &file,
                &mut self.entries,
                "clone",
                "Clone Repository…",
                MenuAction::Clone,
                true,
                None,
            );
            Self::push(
                &file,
                &mut self.entries,
                "initialize",
                "Initialize Repository…",
                MenuAction::Initialize,
                true,
                None,
            );
            if !recent.is_empty() {
                let recent_menu = Submenu::new("Open Recent", true);
                for (index, path) in recent.iter().enumerate() {
                    let label = path.display().to_string();
                    Self::push(
                        &recent_menu,
                        &mut self.entries,
                        &format!("recent-{index}"),
                        &label,
                        MenuAction::OpenRecent(path.clone()),
                        true,
                        None,
                    );
                }
                let _ = file.append(&recent_menu);
            }
            #[cfg(target_os = "windows")]
            {
                let _ = file.append(&PredefinedMenuItem::separator());
                Self::push(
                    &file,
                    &mut self.entries,
                    "settings",
                    "Settings…",
                    MenuAction::Settings,
                    true,
                    None,
                );
                let _ = file.append(&PredefinedMenuItem::separator());
                Self::push(
                    &file,
                    &mut self.entries,
                    "quit",
                    "Exit",
                    MenuAction::Quit,
                    true,
                    Some(Self::accelerator(Code::KeyQ).unwrap()),
                );
            }
            top.push(file);

            let repository = Submenu::new("Repository", true);
            for (id, label, action, key) in [
                ("fetch", "Fetch", MenuAction::Fetch, None),
                ("pull", "Pull", MenuAction::Pull, None),
                ("push", "Push / Publish", MenuAction::Push, None),
                ("refresh", "Refresh", MenuAction::Refresh, Some(Code::KeyR)),
            ] {
                Self::push(
                    &repository,
                    &mut self.entries,
                    id,
                    label,
                    action,
                    false,
                    key.map(|key| Self::accelerator(key).unwrap()),
                );
            }
            top.push(repository);

            let view = Submenu::new("View", true);
            for (id, label, tab) in [
                ("changes", "Changes", 0),
                ("history", "History", 1),
                ("branches", "Branches", 2),
                ("remotes", "Remotes", 3),
                ("files", "Files", 5),
                ("repository-tools", "Repository Tools", 6),
                ("lfs", "LFS / External Tools", 8),
                ("hosting", "Hosting Accounts", 10),
                ("search", "Code & Diff Search", 9),
            ] {
                Self::push(
                    &view,
                    &mut self.entries,
                    id,
                    label,
                    MenuAction::Workspace(tab),
                    true,
                    None,
                );
            }
            let _ = view.append(&PredefinedMenuItem::separator());
            Self::push(
                &view,
                &mut self.entries,
                "focus",
                "Toggle Focus Mode",
                MenuAction::Focus,
                true,
                Some(Self::accelerator(Code::KeyM).unwrap()),
            );
            top.push(view);

            let window = Submenu::new("Window", true);
            Self::push(
                &window,
                &mut self.entries,
                "new-window",
                "New Window",
                MenuAction::NewWindow,
                true,
                None,
            );
            top.push(window);

            self.menu = Menu::new();
            for submenu in top {
                let _ = self.menu.append(&submenu);
            }
            self.recent = recent.to_vec();
            self.attached = false;
        }

        pub fn poll(
            &mut self,
            _frame: &eframe::Frame,
            state: super::NativeMenuState<'_>,
            ctx: &egui::Context,
        ) -> Vec<MenuAction> {
            if self.recent != state.recent {
                self.rebuild(state.recent);
            }
            if !self.event_handler_set {
                let sender = self.event_tx.clone();
                let context = ctx.clone();
                MenuEvent::set_event_handler(Some(move |event| {
                    let _ = sender.send(event);
                    context.request_repaint();
                }));
                self.event_handler_set = true;
            }

            for (item, action) in &self.entries {
                if matches!(
                    action,
                    MenuAction::Open | MenuAction::Refresh | MenuAction::Focus | MenuAction::Quit
                ) {
                    let _ =
                        item.set_accelerator(Self::configured_accelerator(action, state.settings));
                }
                let enabled = match action {
                    MenuAction::Fetch | MenuAction::Pull => {
                        state.repo_open && !state.operation_running
                    }
                    MenuAction::Push => {
                        state.repo_open && state.can_push && !state.operation_running
                    }
                    MenuAction::Refresh => state.repo_open && !state.operation_running,
                    MenuAction::Open
                    | MenuAction::Clone
                    | MenuAction::Initialize
                    | MenuAction::OpenRecent(_) => !state.operation_running,
                    _ => true,
                };
                item.set_enabled(enabled);
            }

            if !self.attached {
                #[cfg(target_os = "macos")]
                {
                    self.menu.init_for_nsapp();
                    self.attached = true;
                }
                #[cfg(target_os = "windows")]
                if let Ok(handle) = _frame.window_handle()
                    && let RawWindowHandle::Win32(handle) = handle.as_raw()
                {
                    // The HWND comes from eframe's live native window and remains valid here.
                    self.attached = unsafe { self.menu.init_for_hwnd(handle.hwnd.get()) }.is_ok();
                }
            }

            let mut actions = Vec::new();
            while let Ok(event) = self.event_rx.try_recv() {
                if let Some((_, action)) =
                    self.entries.iter().find(|(item, _)| item.id() == &event.id)
                {
                    actions.push(action.clone());
                }
            }
            actions
        }

        pub fn is_attached(&self) -> bool {
            self.attached
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(super) use native::NativeMenu;

#[cfg(target_os = "linux")]
#[derive(Default)]
pub(super) struct NativeMenu;

#[cfg(target_os = "linux")]
impl NativeMenu {
    pub(super) fn poll(
        &mut self,
        _frame: &eframe::Frame,
        _state: NativeMenuState<'_>,
        _ctx: &eframe::egui::Context,
    ) -> Vec<MenuAction> {
        Vec::new()
    }

    pub(super) fn is_attached(&self) -> bool {
        false
    }
}
