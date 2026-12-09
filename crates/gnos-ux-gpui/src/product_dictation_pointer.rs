//! DICTATION-UX-02: the pointer, on which screen, while a dictation runs.
//!
//! The bubble stands on the pointer's screen and the companion follows the
//! pointer over every window, where no Gnosix surface sees it move. So the
//! shell asks Hyprland where the pointer is (`j/cursorpos`, read-only,
//! `gnosix_hyprland::pointer`), and only **while a dictation is live**:
//! at rest the thread waits on the indicator registry and reads nothing.
//!
//! One process serves every screen, so there is one tracker for all of
//! them, like the indicator registry. Fail closed: when Hyprland cannot be
//! read, the pointer is unknown and no screen shows a bubble (the Deck's
//! card still shows the state); a receipt says so.

use futures::StreamExt;
use futures::channel::mpsc as async_mpsc;
use gnosix_hyprland::pointer::{PointerOnOutput, locate};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How often the pointer is read while a dictation is live.
const POINTER_PERIOD: Duration = Duration::from_millis(33);
/// How long the screens' layout is trusted before it is read again.
const OUTPUTS_PERIOD: Duration = Duration::from_secs(1);

/// What the screens' scenes read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DictationPointer {
    /// Whether a dictation is live.
    pub live: bool,
    /// The pointer now, on its screen; `None` when unknown or between
    /// screens.
    pub at: Option<PointerOnOutput>,
    /// The screen the pointer was on when the dictation began.
    pub started_on: Option<String>,
    /// DICTATION-LATENCY-01: when the shell saw the dictation become live.
    pub started_at: Option<Instant>,
}

#[derive(Default)]
struct Shared {
    state: Mutex<DictationPointer>,
    subscribers: Mutex<Vec<async_mpsc::UnboundedSender<()>>>,
}

/// The tracker every scene reads.
#[derive(Clone)]
pub struct PointerTracker {
    shared: Arc<Shared>,
}

impl PointerTracker {
    pub fn get(&self) -> DictationPointer {
        self.shared
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// A message on each change.
    pub fn subscribe(&self) -> async_mpsc::UnboundedReceiver<()> {
        let (sender, receiver) = async_mpsc::unbounded();
        self.shared
            .subscribers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(sender);
        receiver
    }

    fn set(&self, next: DictationPointer) {
        {
            let mut state = self.shared.state.lock().unwrap_or_else(|e| e.into_inner());
            if *state == next {
                return;
            }
            *state = next;
        }
        self.shared
            .subscribers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|s| s.unbounded_send(()).is_ok());
    }
}

/// The process-wide tracker; its thread starts with the first reader.
pub fn tracker() -> &'static PointerTracker {
    static TRACKER: OnceLock<PointerTracker> = OnceLock::new();
    TRACKER.get_or_init(|| {
        let tracker = PointerTracker {
            shared: Arc::new(Shared::default()),
        };
        let running = tracker.clone();
        std::thread::spawn(move || run(running));
        tracker
    })
}

fn run(tracker: PointerTracker) {
    let registry = crate::product_indicator::registry();
    let Ok(mut revisions) = registry.subscribe() else {
        println!("GNOS_UX_DICTATION_POINTER state=unavailable detail=no_indicator_registry");
        return;
    };
    let backend = gnosix_hyprland::HyprctlLuaBackend::from_env().ok();
    if backend.is_none() {
        println!("GNOS_UX_DICTATION_POINTER state=unavailable detail=no_hyprland_session");
    }
    let mut outputs = Vec::new();
    let mut outputs_read: Option<Instant> = None;
    let mut reported_failure = false;
    // DICTATION-LATENCY-01: what was last published, as lengths only.
    let mut published: Option<(&'static str, usize, usize)> = None;
    loop {
        let active = registry.active_publisher();
        let live = active.is_some();
        if let Some(snapshot) = &active {
            let started = tracker.get().started_at.unwrap_or_else(Instant::now);
            let seen = (
                snapshot.state.as_str(),
                snapshot.text.chars().count(),
                snapshot.tentative.chars().count(),
            );
            if published != Some(seen) {
                println!(
                    "GNOS_UX_DICTATION_PUBLISHED t_ms={} state={} text_len={} tentative_len={} generation={}",
                    started.elapsed().as_millis(),
                    seen.0,
                    seen.1,
                    seen.2,
                    snapshot.generation
                );
                published = Some(seen);
            }
        }
        if !live {
            if published.take().is_some() {
                let t = tracker
                    .get()
                    .started_at
                    .map_or(0, |at| at.elapsed().as_millis());
                println!("GNOS_UX_DICTATION_PUBLISHED t_ms={t} state=idle");
            }
            tracker.set(DictationPointer::default());
            outputs_read = None;
            // At rest: wait for the next published change, read nothing.
            if futures::executor::block_on(revisions.next()).is_none() {
                return;
            }
            continue;
        }
        let mut next = tracker.get();
        if !next.live {
            next = DictationPointer {
                live: true,
                started_at: Some(Instant::now()),
                ..DictationPointer::default()
            };
        }
        next.at = backend.as_ref().and_then(|backend| {
            if outputs_read.is_none_or(|at| at.elapsed() >= OUTPUTS_PERIOD) {
                match backend.observe_outputs() {
                    Ok(read) => {
                        outputs = read;
                        outputs_read = Some(Instant::now());
                    }
                    Err(error) => {
                        if !reported_failure {
                            println!(
                                "GNOS_UX_DICTATION_POINTER state=unavailable detail=outputs_{error:?}"
                            );
                            reported_failure = true;
                        }
                        return None;
                    }
                }
            }
            match backend.observe_pointer() {
                Ok(point) => {
                    reported_failure = false;
                    locate(&outputs, point)
                }
                Err(error) => {
                    if !reported_failure {
                        println!(
                            "GNOS_UX_DICTATION_POINTER state=unavailable detail=pointer_{error:?}"
                        );
                        reported_failure = true;
                    }
                    None
                }
            }
        });
        if next.started_on.is_none() {
            next.started_on = next.at.as_ref().map(|at| at.output.clone());
            if let Some(screen) = &next.started_on {
                println!("GNOS_UX_DICTATION_POINTER state=live started_on={screen}");
            }
        }
        tracker.set(next);
        std::thread::sleep(POINTER_PERIOD);
        // Drain the revisions published meanwhile; the loop reads the
        // registry itself.
        while revisions.try_recv().is_ok() {}
    }
}
