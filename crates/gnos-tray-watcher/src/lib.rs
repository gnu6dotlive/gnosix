//! TRAY-02: Gnosix's own StatusNotifierItem watcher.
//!
//! Applications (Qt, GTK through libappindicator, Electron…) register their
//! tray icon with the watcher, and hosts such as Gnosix's tray read the list
//! from it. The freedesktop protocol kept KDE's historical bus name,
//! `org.kde.StatusNotifierWatcher`, which is the name applications look for;
//! no KDE code is involved.
//!
//! The name is requested with `DO_NOT_QUEUE` and without
//! `REPLACE_EXISTING`: when another watcher already owns it, this one
//! reports `NameTaken` and exports nothing, so it never displaces a running
//! watcher.

pub mod registry;

use futures_lite::StreamExt;
use registry::Registry;
use std::sync::{Arc, Mutex, MutexGuard};
use zbus::fdo::{DBusProxy, RequestNameFlags, RequestNameReply};
use zbus::message::Header;
use zbus::object_server::SignalEmitter;

pub const BUS_NAME: &str = "org.kde.StatusNotifierWatcher";
pub const OBJECT_PATH: &str = "/StatusNotifierWatcher";

/// What happened, for receipts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatcherEvent {
    Serving,
    ItemRegistered(String),
    ItemUnregistered(String),
    HostRegistered(String),
    HostsUnregistered(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServeError {
    Connect(String),
    Export(String),
    /// Another watcher owns the name; nothing was exported.
    NameTaken {
        owner: Option<String>,
    },
    Request(String),
}

impl std::fmt::Display for ServeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Connect(e) => write!(f, "connect: {e}"),
            Self::Export(e) => write!(f, "export: {e}"),
            Self::NameTaken { owner } => write!(
                f,
                "{BUS_NAME} is owned by {}",
                owner.as_deref().unwrap_or("another client")
            ),
            Self::Request(e) => write!(f, "request name: {e}"),
        }
    }
}

impl std::error::Error for ServeError {}

type Publish = Box<dyn Fn(WatcherEvent) + Send + Sync>;

struct Shared {
    registry: Mutex<Registry>,
    publish: Publish,
}

impl Shared {
    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.registry
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

struct Watcher {
    shared: Arc<Shared>,
}

fn sender_of(header: &Header<'_>) -> String {
    header.sender().map(|s| s.to_string()).unwrap_or_default()
}

#[zbus::interface(name = "org.kde.StatusNotifierWatcher")]
impl Watcher {
    async fn register_status_notifier_item(
        &self,
        service: &str,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) {
        let id = self
            .shared
            .registry()
            .register_item(&sender_of(&header), service);
        if let Some(id) = id {
            let _ = Self::status_notifier_item_registered(&emitter, &id).await;
            let _ = self
                .registered_status_notifier_items_changed(&emitter)
                .await;
            (self.shared.publish)(WatcherEvent::ItemRegistered(id));
        }
    }

    async fn register_status_notifier_host(
        &self,
        service: &str,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) {
        let first = !self.shared.registry().has_host();
        let added = self
            .shared
            .registry()
            .register_host(&sender_of(&header), service);
        if added {
            let _ = Self::status_notifier_host_registered(&emitter).await;
            if first {
                let _ = self
                    .is_status_notifier_host_registered_changed(&emitter)
                    .await;
            }
            (self.shared.publish)(WatcherEvent::HostRegistered(service.to_owned()));
        }
    }

    #[zbus(property)]
    fn registered_status_notifier_items(&self) -> Vec<String> {
        self.shared.registry().items()
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        self.shared.registry().has_host()
    }

    #[zbus(property)]
    fn protocol_version(&self) -> i32 {
        0
    }

    #[zbus(signal)]
    async fn status_notifier_item_registered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_item_unregistered(
        emitter: &SignalEmitter<'_>,
        service: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_host_registered(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn status_notifier_host_unregistered(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

/// Serves until the connection fails. Returns `NameTaken` immediately when
/// another watcher owns the name.
pub async fn serve_on<F>(connection: &zbus::Connection, publish: F) -> Result<(), ServeError>
where
    F: Fn(WatcherEvent) + Send + Sync + 'static,
{
    let shared = Arc::new(Shared {
        registry: Mutex::new(Registry::default()),
        publish: Box::new(publish),
    });
    let dbus = DBusProxy::new(connection)
        .await
        .map_err(|e| ServeError::Connect(e.to_string()))?;
    // Subscribe before taking the name, so no departure is missed.
    let mut departures = dbus
        .receive_name_owner_changed()
        .await
        .map_err(|e| ServeError::Connect(e.to_string()))?;
    let objects = connection.object_server();
    objects
        .at(
            OBJECT_PATH,
            Watcher {
                shared: shared.clone(),
            },
        )
        .await
        .map_err(|e| ServeError::Export(e.to_string()))?;
    let reply = connection
        .request_name_with_flags(BUS_NAME, RequestNameFlags::DoNotQueue.into())
        .await;
    match reply {
        Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {}
        Ok(RequestNameReply::Exists | RequestNameReply::InQueue) | Err(zbus::Error::NameTaken) => {
            let _ = objects.remove::<Watcher, _>(OBJECT_PATH).await;
            let owner = dbus
                .get_name_owner(BUS_NAME.try_into().expect("valid bus name"))
                .await
                .ok()
                .map(|owner| owner.to_string());
            return Err(ServeError::NameTaken { owner });
        }
        Err(error) => {
            let _ = objects.remove::<Watcher, _>(OBJECT_PATH).await;
            return Err(ServeError::Request(error.to_string()));
        }
    }
    (shared.publish)(WatcherEvent::Serving);
    let emitter = SignalEmitter::new(connection, OBJECT_PATH)
        .map_err(|e| ServeError::Export(e.to_string()))?;
    let iface = objects
        .interface::<_, Watcher>(OBJECT_PATH)
        .await
        .map_err(|e| ServeError::Export(e.to_string()))?;
    while let Some(change) = departures.next().await {
        let Ok(args) = change.args() else {
            continue;
        };
        if args.new_owner().is_some() {
            continue;
        }
        let (items, hosts) = shared.registry().name_vanished(args.name().as_str());
        for id in &items {
            let _ = Watcher::status_notifier_item_unregistered(&emitter, id).await;
            (shared.publish)(WatcherEvent::ItemUnregistered(id.clone()));
        }
        if !items.is_empty() {
            let _ = iface
                .get()
                .await
                .registered_status_notifier_items_changed(&emitter)
                .await;
        }
        if hosts > 0 {
            let _ = Watcher::status_notifier_host_unregistered(&emitter).await;
            if !shared.registry().has_host() {
                let _ = iface
                    .get()
                    .await
                    .is_status_notifier_host_registered_changed(&emitter)
                    .await;
            }
            (shared.publish)(WatcherEvent::HostsUnregistered(hosts));
        }
    }
    Err(ServeError::Connect("name owner stream ended".into()))
}

/// Serves on the session bus from the calling thread.
pub fn run_session<F>(publish: F) -> Result<(), ServeError>
where
    F: Fn(WatcherEvent) + Send + Sync + 'static,
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| ServeError::Connect(e.to_string()))?;
    runtime.block_on(async move {
        let connection = zbus::Connection::session()
            .await
            .map_err(|e| ServeError::Connect(e.to_string()))?;
        serve_on(&connection, publish).await
    })
}
