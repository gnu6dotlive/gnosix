//! Agnosix Q11 surfaces in the scene: overview, window switcher, polkit
//! prompt, capture/share and the clipboard panel. The pure models live in
//! `overview_surface`, `polkit_prompt`, `capture_share` and
//! `clipboard_history`; here they are opened from the shell keyboard, driven
//! by keys, carried out through the typed workspace/window activations, and
//! painted as modal shell layers.

use super::*;
use crate::capture_share::{CaptureReceipt, CaptureSource, CaptureStage};
use crate::overview_surface::{Overview, OverviewAction, OverviewKey, Switcher};
use crate::polkit_prompt::{PolkitPrompt, PolkitRequest, PolkitResult};
use crate::product_scene::ProductApplicationContent;
use gpui::{InteractiveElement, MouseButton, ParentElement, Styled, px};

/// Start the continuous Wayland clipboard watcher once per process:
/// `wl-paste --watch` feeds every selection change to
/// `gnosix-window-card-helper clipboard`, which writes a `clipboard` JSON
/// line on the shell socket. A stale watcher from a previous process is
/// killed through the PID file in the runtime directory.
pub(super) fn ensure_clipboard_watcher() {
    static STARTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    STARTED.get_or_init(|| {
        let pid_path = if let Some(socket) = std::env::var_os("GNOSIX_WINDOW_CARD_SOCKET") {
            std::path::PathBuf::from(socket)
                .parent()
                .map(|dir| dir.join("clipboard-watch.pid"))
                .unwrap_or_else(|| std::path::PathBuf::from("/tmp/opencode/clipboard-watch.pid"))
        } else {
            let base = std::env::var_os("XDG_RUNTIME_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::path::PathBuf::from("/tmp"));
            base.join("gnosix").join("clipboard-watch.pid")
        };
        if let Some(dir) = pid_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(pid) = std::fs::read_to_string(&pid_path) {
            let pid = pid.trim();
            if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) {
                let _ = std::process::Command::new("kill")
                    .arg(pid)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
            }
        }
        let helper = std::env::current_exe()
            .ok()
            .and_then(|exe| {
                exe.parent()
                    .map(|dir| dir.join("gnosix-window-card-helper"))
            })
            .filter(|path| path.exists())
            .unwrap_or_else(|| std::path::PathBuf::from("gnosix-window-card-helper"));
        if let Ok(child) = std::process::Command::new("wl-paste")
            .args(["--no-newline", "--type", "text", "--watch"])
            .arg(&helper)
            .arg("clipboard")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            let _ = std::fs::write(&pid_path, format!("{}\n", child.id()));
            println!(
                "GNOS_UX_Q11 surface=clipboard authority=wl-paste-watch state=started pid={}",
                child.id()
            );
        }
    });
}

#[derive(Clone, Debug)]
enum Q11Click {
    Overview(crate::overview_surface::OverviewItem),
    SwitcherRow(usize),
    PolkitCancel,
    PolkitSubmit,
    CaptureSource,
    ShareSource,
    CaptureVideo,
    CaptureDo,
    ShareRequest,
    PortalAllow,
    PortalDeny,
    ShareStop,
    CaptureCancel,
    ClipboardEntry(usize),
    ClipboardClear,
}

impl SceneHost {
    pub(super) fn open_overview(&mut self, cx: &mut Context<Self>) {
        self.refresh_product_runtime();
        let targets: Vec<(String, bool, crate::product_scene::ProductWorkspaceContent)> = self
            .product_runtime
            .workspace_manager_targets()
            .iter()
            .map(|t| {
                (
                    t.label.clone(),
                    self.product_runtime.workspace_manager_is_active(t),
                    t.clone(),
                )
            })
            .collect();
        let labels: Vec<(String, bool)> = targets.iter().map(|(l, a, _)| (l.clone(), *a)).collect();
        let windows: Vec<(usize, ProductApplicationContent)> = self
            .product_runtime
            .application_targets()
            .iter()
            .filter_map(|app| {
                let ws = app.workspace?;
                let index = targets
                    .iter()
                    .position(|(_, _, t)| t.reference.workspace_id() == ws.workspace_id())?;
                Some((index, app.clone()))
            })
            .collect();
        let overview = Overview::from_parts(&labels, &windows);
        println!(
            "GNOS_UX_Q11 surface=overview state=open spaces={} windows={}",
            overview.spaces.len(),
            overview
                .spaces
                .iter()
                .map(|s| s.windows.len())
                .sum::<usize>()
        );
        self.q11_overview = Some(overview);
        self.q11_switcher = None;
        cx.notify();
    }

    pub(super) fn open_switcher(&mut self, cx: &mut Context<Self>) {
        self.refresh_product_runtime();
        let targets: Vec<(String, crate::product_scene::ProductWorkspaceContent)> = self
            .product_runtime
            .workspace_manager_targets()
            .iter()
            .map(|t| (t.label.clone(), t.clone()))
            .collect();
        let windows = self.product_runtime.application_targets().to_vec();
        let switcher = Switcher::build(&[], &windows, |app| {
            let ws = app.workspace?;
            targets
                .iter()
                .find(|(_, t)| t.reference.workspace_id() == ws.workspace_id())
                .map(|(label, _)| label.clone())
        });
        println!(
            "GNOS_UX_Q11 surface=switcher state=open entries={}",
            switcher.entries.len()
        );
        if switcher.entries.is_empty() {
            return;
        }
        self.q11_switcher = Some(switcher);
        self.q11_overview = None;
        cx.notify();
    }

    pub(super) fn open_polkit_lab(&mut self, cx: &mut Context<Self>) {
        self.q11_polkit = Some(PolkitPrompt::open(PolkitRequest::lab(), "ardoise"));
        self.q11_polkit_cookie = None;
        self.q11_polkit_input.clear();
        println!("GNOS_UX_Q11 surface=polkit state=open id=org.gnosix.lab.install authority=lab");
        cx.notify();
    }

    /// A real authorization request arrived from polkitd over the system bus.
    /// The native modal replaces any previous prompt; the previous cookie is
    /// cancelled so its requester does not hang.
    pub(super) fn on_polkit_agent_event(
        &mut self,
        event: crate::polkit_agent::AgentEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            crate::polkit_agent::AgentEvent::Begin(prompt) => {
                if let Some(previous) = self.q11_polkit_cookie.take() {
                    crate::polkit_agent::cancel(&previous);
                }
                let app = prompt
                    .details
                    .get("polkit.requesting-app")
                    .or_else(|| prompt.details.get("app"))
                    .cloned()
                    .unwrap_or_else(|| gnos_i18n::t("System").to_owned());
                let action = if prompt.message.is_empty() {
                    prompt.action_id.clone()
                } else {
                    prompt.message.clone()
                };
                let request = PolkitRequest {
                    app,
                    action,
                    id: prompt.action_id.clone(),
                };
                self.q11_polkit = Some(PolkitPrompt::open(request, ""));
                self.q11_polkit_cookie = Some(prompt.cookie.clone());
                self.q11_polkit_input.clear();
                println!(
                    "GNOS_UX_Q11 surface=polkit state=open id={} authority=dbus cookie={} icon={}",
                    prompt.action_id, prompt.cookie, prompt.icon_name
                );
                cx.notify();
            }
            crate::polkit_agent::AgentEvent::Cancelled { cookie } => {
                if self.q11_polkit_cookie.as_deref() == Some(cookie.as_str()) {
                    self.q11_polkit.take();
                    self.q11_polkit_cookie = None;
                    self.q11_polkit_input.clear();
                    println!(
                        "GNOS_UX_Q11 surface=polkit state=cancelled reason=polkitd cookie={cookie}"
                    );
                    cx.notify();
                }
            }
        }
    }

    fn q11_cancel_polkit(&mut self, reason: &str) {
        if let Some(mut prompt) = self.q11_polkit.take() {
            prompt.cancel();
            let cookie = self.q11_polkit_cookie.take();
            if let Some(cookie) = cookie.as_deref() {
                crate::polkit_agent::cancel(cookie);
            }
            println!(
                "GNOS_UX_Q11 surface=polkit state=cancelled reason={reason} authority={}",
                if cookie.is_some() { "dbus" } else { "lab" }
            );
        }
        self.q11_polkit_input.clear();
    }

    pub(super) fn toggle_q11_clipboard(&mut self, cx: &mut Context<Self>) {
        self.q11_clipboard_open = !self.q11_clipboard_open;
        if self.q11_clipboard_open
            && let Some(text) = crate::clipboard_history::system_clipboard_get()
        {
            let newest = self
                .q11_clipboard
                .entries()
                .first()
                .is_some_and(|entry| entry.text == text);
            if !newest {
                self.q11_clipboard.record("system", &text);
            }
        }
        println!(
            "GNOS_UX_Q11 surface=clipboard state={} entries={} authority=wl-clipboard",
            if self.q11_clipboard_open {
                "open"
            } else {
                "closed"
            },
            self.q11_clipboard.entries().len()
        );
        cx.notify();
    }

    fn q11_submit_polkit(&mut self, password: &str) {
        let Some(mut prompt) = self.q11_polkit.take() else {
            return;
        };
        let now = Instant::now();
        let ok = if prompt.is_lab() {
            password == "ardoise"
        } else {
            crate::polkit_prompt::verify_system_password(password)
        };
        let result = prompt.submit_with(now, ok);
        let had_cookie = self.q11_polkit_cookie.is_some();
        if matches!(result, PolkitResult::Granted)
            && let Some(cookie) = self.q11_polkit_cookie.take()
        {
            crate::polkit_agent::accept(&cookie);
        }
        match result {
            PolkitResult::Granted => println!(
                "GNOS_UX_Q11 surface=polkit state=granted action={} authority={}",
                prompt.request.action,
                if prompt.is_lab() {
                    "lab"
                } else if had_cookie {
                    "pam+dbus"
                } else {
                    "pam"
                }
            ),
            PolkitResult::Refused => println!(
                "GNOS_UX_Q11 surface=polkit state=refused fails={} cooldown_s={}",
                prompt.fails(),
                prompt.remaining_cooldown(now)
            ),
            _ => {}
        }
        if prompt.is_open() {
            self.q11_polkit = Some(prompt);
        }
    }

    /// Real screenshot authority through the xdg desktop portal
    /// (org.freedesktop.portal.Screenshot): runs off the UI thread and logs
    /// the returned file URI (or the refusal/unavailability).
    fn q11_portal_screenshot(source: CaptureSource) {
        use ashpd::desktop::screenshot::{AvailableTargets, Screenshot};
        let target = match source {
            CaptureSource::Zone => AvailableTargets::Area,
            CaptureSource::Window => AvailableTargets::Window,
            CaptureSource::Output => AvailableTargets::Screen,
        };
        std::thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(ashpd::Error::from)
                .and_then(|runtime| {
                    runtime.block_on(async {
                        let request = Screenshot::request()
                            .interactive(true)
                            .modal(true)
                            .target(target)
                            .send()
                            .await?;
                        let response = request.response()?;
                        Ok::<String, ashpd::Error>(response.uri().as_str().to_owned())
                    })
                });
            match result {
                Ok(uri) => println!(
                    "GNOS_UX_Q11 surface=capture authority=xdg-portal source={source:?} outcome=ok uri={uri}"
                ),
                Err(error) => println!(
                    "GNOS_UX_Q11 surface=capture authority=xdg-portal source={source:?} outcome=refused detail={error}"
                ),
            }
        });
    }

    fn q11_click(&mut self, action: Q11Click, cx: &mut Context<Self>) {
        match action {
            Q11Click::Overview(item) => {
                if let Some(mut overview) = self.q11_overview.take() {
                    overview.select(item);
                    match item {
                        crate::overview_surface::OverviewItem::Space(space) => {
                            self.q11_activate_workspace(space, cx);
                        }
                        crate::overview_surface::OverviewItem::Window { space, window } => {
                            if let Some(w) = overview
                                .spaces
                                .get(space)
                                .and_then(|s| s.windows.get(window))
                            {
                                let id = w.id.clone();
                                self.q11_activate_window(&id, cx);
                            }
                        }
                    }
                }
            }
            Q11Click::SwitcherRow(index) => {
                if let Some(mut switcher) = self.q11_switcher.take() {
                    switcher.select(index);
                    if let Some(id) = switcher.activate() {
                        self.q11_activate_window(&id, cx);
                    }
                }
            }
            Q11Click::PolkitCancel => self.q11_cancel_polkit("button"),
            Q11Click::PolkitSubmit => {
                let password = std::mem::take(&mut self.q11_polkit_input);
                self.q11_submit_polkit(&password);
            }
            Q11Click::CaptureSource => {
                let next = match self.q11_capture.source() {
                    CaptureSource::Zone => CaptureSource::Window,
                    CaptureSource::Window => CaptureSource::Output,
                    CaptureSource::Output => CaptureSource::Zone,
                };
                self.q11_capture.choose_source(next);
            }
            Q11Click::ShareSource => {
                let next = match self.q11_capture.share_source() {
                    crate::capture_share::ShareSource::Output => {
                        crate::capture_share::ShareSource::Window
                    }
                    crate::capture_share::ShareSource::Window => {
                        crate::capture_share::ShareSource::Zone
                    }
                    crate::capture_share::ShareSource::Zone => {
                        crate::capture_share::ShareSource::Output
                    }
                };
                self.q11_capture.choose_share(next);
            }
            Q11Click::CaptureVideo => self.q11_capture.toggle_video(),
            Q11Click::CaptureDo => {
                if self.q11_capture.stage() == CaptureStage::Choose {
                    let source = self.q11_capture.source();
                    match self.q11_capture.capture() {
                        Some(CaptureReceipt::Captured { source, .. }) => {
                            println!(
                                "GNOS_UX_Q11 surface=capture state=captured source={source:?} authority=xdg-portal"
                            );
                            Self::q11_portal_screenshot(source);
                        }
                        Some(other) => println!("GNOS_UX_Q11 surface=capture receipt={other:?}"),
                        None => {
                            println!(
                                "GNOS_UX_Q11 surface=capture state=zone_select authority=xdg-portal"
                            );
                            Self::q11_portal_screenshot(CaptureSource::Zone);
                            self.q11_capture.cancel_zone();
                        }
                    }
                    let _ = source;
                }
            }
            Q11Click::ShareRequest => {
                if self.q11_capture.request_share() {
                    println!("GNOS_UX_Q11 surface=capture state=portal");
                }
            }
            Q11Click::PortalAllow => {
                let receipt = self
                    .q11_capture
                    .portal_answer(true, Instant::now(), "output", None);
                println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
                if matches!(receipt, CaptureReceipt::SharingStarted { .. }) {
                    crate::screencast::start(
                        self.q11_capture.share_source(),
                        self.q11_capture.video(),
                    );
                }
            }
            Q11Click::PortalDeny => {
                let receipt = self
                    .q11_capture
                    .portal_answer(false, Instant::now(), "output", None);
                println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
            }
            Q11Click::ShareStop => {
                crate::screencast::stop();
                let receipt = self.q11_capture.stop_sharing();
                println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
            }
            Q11Click::CaptureCancel => {
                crate::screencast::stop();
                self.q11_capture.close();
                self.q11_zone_start = None;
                self.q11_zone_end = None;
                println!("GNOS_UX_Q11 surface=capture state=closed reason=button");
            }
            Q11Click::ClipboardEntry(index) => {
                if let Some(text) = self.q11_clipboard.activate(index) {
                    let ok = crate::clipboard_history::system_clipboard_set(&text);
                    println!(
                        "GNOS_UX_Q11 surface=clipboard action=copy entry={index} outcome={}",
                        if ok { "Ok" } else { "unavailable" }
                    );
                }
            }
            Q11Click::ClipboardClear => {
                self.q11_clipboard.clear();
                let ok = crate::clipboard_history::system_clipboard_clear();
                println!(
                    "GNOS_UX_Q11 surface=clipboard action=clear outcome={}",
                    if ok { "Ok" } else { "unavailable" }
                );
            }
        }
        cx.notify();
    }

    pub(super) fn on_clipboard_wire_text(&mut self, text: String, cx: &mut Context<Self>) {
        if self
            .q11_clipboard
            .entries()
            .first()
            .is_some_and(|entry| entry.text == text)
        {
            return;
        }
        self.q11_clipboard.record("system", &text);
        println!(
            "GNOS_UX_Q11 surface=clipboard action=observed characters={} entries={}",
            text.chars().count(),
            self.q11_clipboard.entries().len()
        );
        cx.notify();
    }

    fn q11_zone_start_at(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        self.q11_zone_start = Some((x, y));
        self.q11_zone_end = Some((x, y));
        cx.notify();
    }

    fn q11_zone_move_to(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        if self.q11_zone_start.is_some() {
            self.q11_zone_end = Some((x, y));
            cx.notify();
        }
    }

    fn q11_zone_finish(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(start) = self.q11_zone_start.take() else {
            return;
        };
        self.q11_zone_end = None;
        let receipt = self.q11_capture.finish_zone(start, (x, y));
        match receipt {
            CaptureReceipt::ZoneTaken { rect } => {
                println!(
                    "GNOS_UX_Q11 surface=capture state=zone_taken rect={}x{}+{}+{} authority=grim",
                    rect.2, rect.3, rect.0, rect.1
                );
                Self::q11_zone_grim(rect);
            }
            CaptureReceipt::ZoneCancelled => {
                println!("GNOS_UX_Q11 surface=capture state=zone_cancelled");
            }
            other => println!("GNOS_UX_Q11 surface=capture receipt={other:?}"),
        }
        cx.notify();
    }

    /// Real capture of the drawn zone with grim (`grim -g "x,y WxH"`) into
    /// `$XDG_PICTURES_DIR/capture.png` (fallback `~/Pictures/capture.png`).
    fn q11_zone_grim(rect: (i32, i32, i32, i32)) {
        std::thread::spawn(move || {
            let dir = std::env::var_os("XDG_PICTURES_DIR")
                .map(std::path::PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME")
                        .map(|home| std::path::PathBuf::from(home).join("Pictures"))
                })
                .unwrap_or_else(|| std::path::PathBuf::from("/tmp/opencode"));
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("capture.png");
            let geometry = format!("{},{} {}x{}", rect.0, rect.1, rect.2, rect.3);
            match std::process::Command::new("grim")
                .args(["-g", &geometry])
                .arg(&path)
                .output()
            {
                Ok(output) if output.status.success() => println!(
                    "GNOS_UX_Q11 surface=capture state=zone_saved path={}",
                    path.display()
                ),
                Ok(output) => println!(
                    "GNOS_UX_Q11 surface=capture state=zone_failed detail={}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
                Err(error) => {
                    println!("GNOS_UX_Q11 surface=capture state=zone_failed detail={error}")
                }
            }
        });
    }

    pub(super) fn q11_modal_open(&self) -> bool {
        self.q11_overview.is_some()
            || self.q11_switcher.is_some()
            || self.q11_polkit.is_some()
            || self.q11_capture.is_open()
            || self.q11_clipboard_open
    }

    fn q11_activate_workspace(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(target) = self
            .product_runtime
            .workspace_manager_targets()
            .get(index)
            .cloned()
        else {
            return;
        };
        println!(
            "GNOS_UX_Q11 surface=overview action=space label={}",
            target.label
        );
        #[cfg(feature = "r13-production-client")]
        self.activate_workspace_intent(target, cx);
        #[cfg(not(feature = "r13-production-client"))]
        {
            let _ = target;
        }
    }

    fn q11_activate_window(&mut self, id: &str, cx: &mut Context<Self>) {
        let target = self
            .product_runtime
            .application_targets()
            .iter()
            .find(|app| format!("{:02x?}", app.reference.surface_id().as_bytes()) == id)
            .cloned();
        let Some(target) = target else {
            println!("GNOS_UX_Q11 surface=window action=focus id={id} outcome=STALE");
            return;
        };
        #[cfg(feature = "r13-production-client")]
        {
            let record = self
                .product_controller
                .focus_application(&mut self.product_runtime, target.clone());
            println!(
                "GNOS_UX_Q11 surface=window action=focus pid={} outcome={}",
                target.process_id,
                record.terminal.map_or("NONE", |t| t.as_str())
            );
        }
        #[cfg(not(feature = "r13-production-client"))]
        println!(
            "GNOS_UX_Q11 surface=window action=focus pid={} outcome=NO_CLIENT",
            target.process_id
        );
        let _ = cx;
    }

    /// Keyboard ownership of the Q11 modal surfaces. Returns true when the
    /// key belonged to the open surface (the rest of the shell ignores it).
    pub(super) fn q11_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let key = event.keystroke.key.as_str();
        let modifiers = &event.keystroke.modifiers;
        // Triggers (when the shell has the keyboard): Super+A overview,
        // Super+W switcher, Super+Shift+P capture/share, Super+V clipboard,
        // Super+Alt+P lab polkit prompt.
        if modifiers.platform && !modifiers.control && !modifiers.alt {
            match key.to_ascii_lowercase().as_str() {
                "a" if !modifiers.shift => {
                    if self.q11_overview.is_some() {
                        self.q11_overview = None;
                        println!("GNOS_UX_Q11 surface=overview state=closed");
                    } else {
                        self.open_overview(cx);
                    }
                    return true;
                }
                "w" if !modifiers.shift => {
                    if let Some(switcher) = self.q11_switcher.as_mut() {
                        switcher.move_selection(1);
                        println!(
                            "GNOS_UX_Q11 surface=switcher action=select index={}",
                            switcher.selected
                        );
                        cx.notify();
                    } else {
                        self.open_switcher(cx);
                    }
                    return true;
                }
                "p" if modifiers.shift => {
                    if self.q11_capture.is_open() {
                        crate::screencast::stop();
                        self.q11_capture.close();
                        println!("GNOS_UX_Q11 surface=capture state=closed");
                    } else {
                        self.q11_capture.open();
                        println!("GNOS_UX_Q11 surface=capture state=open");
                    }
                    cx.notify();
                    return true;
                }
                "v" if !modifiers.shift => {
                    self.toggle_q11_clipboard(cx);
                    return true;
                }
                _ => {}
            }
        }
        if modifiers.platform
            && modifiers.alt
            && !modifiers.control
            && key.eq_ignore_ascii_case("p")
        {
            self.open_polkit_lab(cx);
            return true;
        }

        if let Some(mut prompt) = self.q11_polkit.take() {
            let now = Instant::now();
            if prompt.tick(now) {
                cx.notify();
            }
            match key {
                "escape" => {
                    prompt.escape();
                    if let Some(cookie) = self.q11_polkit_cookie.take() {
                        crate::polkit_agent::cancel(&cookie);
                    }
                    println!("GNOS_UX_Q11 surface=polkit state=cancelled reason=escape");
                }
                "enter" => {
                    self.q11_polkit = Some(prompt);
                    let password = std::mem::take(&mut self.q11_polkit_input);
                    self.q11_submit_polkit(&password);
                    cx.notify();
                    return true;
                }
                "backspace" => {
                    self.q11_polkit_input.pop();
                }
                k if k.chars().count() == 1
                    && !modifiers.control
                    && !modifiers.platform
                    && !prompt.cooling(now) =>
                {
                    self.q11_polkit_input.push_str(k);
                }
                _ => {}
            }
            if prompt.is_open() {
                self.q11_polkit = Some(prompt);
            } else {
                // Granted or cancelled: the prompt closes.
            }
            cx.notify();
            return true;
        }

        if let Some(mut overview) = self.q11_overview.take() {
            let action = match key {
                "escape" => overview.key(OverviewKey::Escape),
                "right" | "down" => overview.key(OverviewKey::Next),
                "left" | "up" => overview.key(OverviewKey::Previous),
                "home" => overview.key(OverviewKey::First),
                "end" => overview.key(OverviewKey::Last),
                "enter" | "space" => overview.key(OverviewKey::Activate),
                _ => OverviewAction::None,
            };
            match action {
                OverviewAction::Stay => {
                    self.q11_overview = Some(overview);
                }
                OverviewAction::Close => {
                    println!("GNOS_UX_Q11 surface=overview state=closed reason=escape");
                }
                OverviewAction::ActivateSpace(index) => {
                    self.q11_overview = None;
                    self.q11_activate_workspace(index, cx);
                }
                OverviewAction::ActivateWindow(id) => {
                    self.q11_overview = None;
                    self.q11_activate_window(&id, cx);
                }
                OverviewAction::None => {
                    self.q11_overview = Some(overview);
                }
            }
            cx.notify();
            return true;
        }

        if let Some(mut switcher) = self.q11_switcher.take() {
            match key {
                "escape" => {
                    println!("GNOS_UX_Q11 surface=switcher state=closed reason=escape");
                }
                "enter" | "space" => {
                    if let Some(id) = switcher.activate() {
                        self.q11_activate_window(&id, cx);
                    }
                    println!("GNOS_UX_Q11 surface=switcher state=closed reason=activate");
                }
                "down" | "right" => {
                    switcher.move_selection(1);
                    self.q11_switcher = Some(switcher);
                }
                "up" | "left" => {
                    switcher.move_selection(-1);
                    self.q11_switcher = Some(switcher);
                }
                _ => {
                    self.q11_switcher = Some(switcher);
                }
            }
            cx.notify();
            return true;
        }

        if self.q11_capture.is_open() {
            match key {
                "escape" => {
                    crate::screencast::stop();
                    self.q11_capture.close();
                    self.q11_zone_start = None;
                    self.q11_zone_end = None;
                    println!("GNOS_UX_Q11 surface=capture state=closed reason=escape");
                }
                "w" if self.q11_capture.stage() == CaptureStage::Choose => {
                    let next = match self.q11_capture.source() {
                        CaptureSource::Zone => CaptureSource::Window,
                        CaptureSource::Window => CaptureSource::Output,
                        CaptureSource::Output => CaptureSource::Zone,
                    };
                    self.q11_capture.choose_source(next);
                }
                "enter" | "c" if self.q11_capture.stage() == CaptureStage::Choose => {
                    if let Some(receipt) = self.q11_capture.capture() {
                        match receipt {
                            CaptureReceipt::Captured { source, .. } => {
                                println!(
                                    "GNOS_UX_Q11 surface=capture state=captured source={source:?} authority=xdg-portal"
                                );
                                Self::q11_portal_screenshot(source);
                            }
                            other => println!("GNOS_UX_Q11 surface=capture receipt={other:?}"),
                        }
                    } else {
                        println!(
                            "GNOS_UX_Q11 surface=capture state=zone_select authority=xdg-portal"
                        );
                        Self::q11_portal_screenshot(CaptureSource::Zone);
                        self.q11_capture.cancel_zone();
                    }
                }
                "s" if self.q11_capture.stage() == CaptureStage::Choose => {
                    if self.q11_capture.request_share() {
                        println!("GNOS_UX_Q11 surface=capture state=portal");
                    }
                }
                "y" if self.q11_capture.stage() == CaptureStage::Portal => {
                    let receipt =
                        self.q11_capture
                            .portal_answer(true, Instant::now(), "output", None);
                    println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
                    if matches!(receipt, CaptureReceipt::SharingStarted { .. }) {
                        crate::screencast::start(
                            self.q11_capture.share_source(),
                            self.q11_capture.video(),
                        );
                    }
                }
                "n" if self.q11_capture.stage() == CaptureStage::Portal => {
                    let receipt =
                        self.q11_capture
                            .portal_answer(false, Instant::now(), "output", None);
                    println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
                }
                "stop" | "x" if self.q11_capture.stage() == CaptureStage::Sharing => {
                    crate::screencast::stop();
                    let receipt = self.q11_capture.stop_sharing();
                    println!("GNOS_UX_Q11 surface=capture receipt={receipt:?}");
                }
                _ => {}
            }
            cx.notify();
            return true;
        }

        if self.q11_clipboard_open {
            if key == "escape" {
                self.q11_clipboard_open = false;
                cx.notify();
                return true;
            }
            if key == "delete" || key == "backspace" {
                self.q11_clipboard.clear();
                cx.notify();
                return true;
            }
        }
        false
    }

    /// The modal Q11 layer painted above the desk, with pointer hit targets
    /// on every row/action (keyboard stays equivalent).
    pub(super) fn q11_layer(
        &mut self,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        let panel = |title: String, rows: Vec<gpui::AnyElement>| -> gpui::Div {
            div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(viewport.0))
                .h(px(viewport.1))
                .bg(rgba(0x111418cc))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px((viewport.0 - 80.0).clamp(320.0, 760.0)))
                        .max_h(px((viewport.1 - 80.0).max(240.0)))
                        .rounded(px(10.0))
                        .bg(rgba(0x191d22ff))
                        .border_1()
                        .border_color(rgba(0x454c54ff))
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_family(crate::product_fonts::PRODUCT_FONT_SEMIBOLD)
                                .text_size(px(16.0))
                                .text_color(rgba(0xf7f3edff))
                                .child(title),
                        )
                        .children(rows),
                )
        };
        let row = |cx: &mut Context<Self>,
                   text: String,
                   selected: bool,
                   dim: &str,
                   action: Option<Q11Click>|
         -> gpui::AnyElement {
            let el = div()
                .px(px(10.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .when(selected, |d| d.bg(rgba(0x252b31ff)))
                .font_family(if selected {
                    crate::product_fonts::PRODUCT_FONT_SEMIBOLD
                } else {
                    crate::product_fonts::PRODUCT_FONT_REGULAR
                })
                .text_size(px(13.0))
                .text_color(rgba(if selected { 0xf7f3edff } else { 0xa1a6adff }))
                .child(format!("{text}{dim}"));
            let el = if let Some(action) = action {
                el.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &gpui::MouseDownEvent, _, cx| {
                        this.q11_click(action.clone(), cx);
                    }),
                )
            } else {
                el
            };
            el.into_any_element()
        };
        if self.q11_capture.stage() == CaptureStage::ZoneSelect {
            let viewport_size = viewport;
            let selection = self.q11_zone_start.zip(self.q11_zone_end).map(|(a, b)| {
                let x = a.0.min(b.0).max(0.0);
                let y = a.1.min(b.1).max(0.0);
                let w = (a.0 - b.0).abs().min(viewport_size.0 - x);
                let h = (a.1 - b.1).abs().min(viewport_size.1 - y);
                (x, y, w, h)
            });
            let mut overlay = div()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(px(viewport.0))
                .h(px(viewport.1))
                .bg(rgba(0x11141855))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                        this.q11_zone_start_at(
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            cx,
                        );
                    }),
                )
                .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                    this.q11_zone_move_to(
                        f32::from(event.position.x),
                        f32::from(event.position.y),
                        cx,
                    );
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, event: &gpui::MouseUpEvent, _, cx| {
                        this.q11_zone_finish(
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            cx,
                        );
                    }),
                );
            if let Some((x, y, w, h)) = selection {
                overlay = overlay.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(w))
                        .h(px(h))
                        .border_2()
                        .border_color(rgba(0xff6a00ff))
                        .bg(rgba(0xff6a0022)),
                );
            }
            return Some(overlay);
        }
        if self.q11_polkit.is_some() {
            let (app, action, id, message, cooling, dots) = {
                let prompt = self.q11_polkit.as_ref()?;
                let now = Instant::now();
                (
                    prompt.request.app.clone(),
                    prompt.request.action.clone(),
                    prompt.request.id.clone(),
                    prompt.message(now),
                    prompt.cooling(now),
                    "•".repeat(self.q11_polkit_input.chars().count()),
                )
            };
            let rows = vec![
                row(
                    cx,
                    format!("{}: {app}", gnos_i18n::t("Requested by ")),
                    false,
                    "",
                    None,
                ),
                row(cx, action, true, "", None),
                row(cx, id, false, "", None),
                row(
                    cx,
                    format!("{}: {dots}", gnos_i18n::t("Administrator password")),
                    false,
                    "",
                    None,
                ),
                row(cx, message, false, "", None),
                row(
                    cx,
                    gnos_i18n::t("Cancel").to_owned(),
                    false,
                    "",
                    Some(Q11Click::PolkitCancel),
                ),
                row(
                    cx,
                    if cooling {
                        gnos_i18n::t("Cooling down").to_owned()
                    } else {
                        gnos_i18n::t("Authenticate").to_owned()
                    },
                    true,
                    "",
                    (!cooling).then_some(Q11Click::PolkitSubmit),
                ),
            ];
            return Some(panel(
                gnos_i18n::t("Authentication required").to_owned(),
                rows,
            ));
        }
        if self.q11_overview.is_some() {
            let (spaces, selected, items) = {
                let overview = self.q11_overview.as_ref()?;
                (overview.spaces.clone(), overview.selected, overview.items())
            };
            let mut rows = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let hot = index == selected;
                match *item {
                    crate::overview_surface::OverviewItem::Space(space) => {
                        let s = &spaces[space];
                        let count_label = if s.windows.len() > 1 {
                            gnos_i18n::t("windows")
                        } else {
                            gnos_i18n::t("window")
                        };
                        rows.push(row(
                            cx,
                            format!(
                                "{} {} ({} {})",
                                gnos_i18n::t("Space "),
                                s.label,
                                s.windows.len(),
                                count_label
                            ),
                            hot,
                            if s.active { " · active" } else { "" },
                            Some(Q11Click::Overview(*item)),
                        ));
                    }
                    crate::overview_surface::OverviewItem::Window { space, window } => {
                        let w = &spaces[space].windows[window];
                        rows.push(row(
                            cx,
                            format!("  {} — {}", w.title, w.class),
                            hot,
                            if w.focused { " · focused" } else { "" },
                            Some(Q11Click::Overview(*item)),
                        ));
                    }
                }
            }
            return Some(panel(gnos_i18n::t("Overview").to_owned(), rows));
        }
        if self.q11_switcher.is_some() {
            let (entries, selected) = {
                let switcher = self.q11_switcher.as_ref()?;
                (switcher.entries.clone(), switcher.selected)
            };
            let rows = entries
                .iter()
                .enumerate()
                .map(|(index, entry)| {
                    let dim = entry
                        .workspace
                        .as_deref()
                        .map_or(String::new(), |ws| format!(" · {ws}"));
                    row(
                        cx,
                        format!("{} — {}", entry.title, entry.class),
                        index == selected,
                        dim.as_str(),
                        Some(Q11Click::SwitcherRow(index)),
                    )
                })
                .collect();
            return Some(panel(gnos_i18n::t("Windows").to_owned(), rows));
        }
        if self.q11_capture.is_open() {
            let stage = self.q11_capture.stage();
            let rows = match stage {
                CaptureStage::Choose => vec![
                    row(
                        cx,
                        format!("Source: {:?}", self.q11_capture.source()),
                        true,
                        "",
                        Some(Q11Click::CaptureSource),
                    ),
                    row(
                        cx,
                        format!("Share: {:?}", self.q11_capture.share_source()),
                        false,
                        "",
                        Some(Q11Click::ShareSource),
                    ),
                    row(
                        cx,
                        format!("Video: {}", self.q11_capture.video()),
                        false,
                        "",
                        Some(Q11Click::CaptureVideo),
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Capture").to_owned(),
                        true,
                        "",
                        Some(Q11Click::CaptureDo),
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Share").to_owned(),
                        false,
                        "",
                        Some(Q11Click::ShareRequest),
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Cancel").to_owned(),
                        false,
                        "",
                        Some(Q11Click::CaptureCancel),
                    ),
                ],
                CaptureStage::Portal => vec![
                    row(
                        cx,
                        self.q11_capture.preview_share_text("output", None),
                        true,
                        "",
                        None,
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Deny").to_owned(),
                        false,
                        "",
                        Some(Q11Click::PortalDeny),
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Allow").to_owned(),
                        true,
                        "",
                        Some(Q11Click::PortalAllow),
                    ),
                ],
                CaptureStage::Sharing => vec![
                    row(
                        cx,
                        self.q11_capture
                            .recording_clock(Instant::now())
                            .map_or_else(
                                || self.q11_capture.share_what().to_owned(),
                                |clock| format!("{} {clock}", self.q11_capture.share_what()),
                            ),
                        true,
                        "",
                        None,
                    ),
                    row(
                        cx,
                        gnos_i18n::t("Stop").to_owned(),
                        false,
                        "",
                        Some(Q11Click::ShareStop),
                    ),
                ],
                _ => vec![row(
                    cx,
                    gnos_i18n::t("Drag a rectangle on the screen, then release.").to_owned(),
                    true,
                    "",
                    Some(Q11Click::CaptureCancel),
                )],
            };
            return Some(panel(
                gnos_i18n::t("Screen capture and sharing").to_owned(),
                rows,
            ));
        }
        if self.q11_clipboard_open {
            let history = &self.q11_clipboard;
            let mut rows = vec![row(cx, history.status(), true, "", None)];
            for (index, entry) in history.entries().iter().enumerate() {
                rows.push(row(
                    cx,
                    format!("{} — {}", entry.text, entry.app),
                    history.active() == Some(index),
                    "",
                    Some(Q11Click::ClipboardEntry(index)),
                ));
            }
            if !history.is_empty() {
                rows.push(row(
                    cx,
                    gnos_i18n::t("Clear all").to_owned(),
                    false,
                    "",
                    Some(Q11Click::ClipboardClear),
                ));
            }
            return Some(panel(gnos_i18n::t("Clipboard").to_owned(), rows));
        }
        None
    }
}
