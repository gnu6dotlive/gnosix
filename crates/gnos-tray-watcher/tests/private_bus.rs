//! Qualifies the watcher against a private `dbus-daemon`: an item and a host
//! register, the list and the signals follow, a client that leaves takes its
//! item with it, and a second watcher never displaces the first. The
//! operator's session bus is never touched.

use futures_lite::StreamExt;
use gnos_tray_watcher::{BUS_NAME, OBJECT_PATH, ServeError, WatcherEvent, serve_on};
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command as Process, Stdio},
    sync::mpsc,
    time::Duration,
};

struct PrivateBus {
    child: Child,
    address: String,
    _dir: TempDir,
}

struct TempDir(std::path::PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl PrivateBus {
    fn start() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "gnos-tray-watcher-bus-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let config = dir.join("bus.conf");
        std::fs::write(
            &config,
            format!(
                r#"<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <listen>unix:dir={}</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>"#,
                dir.display()
            ),
        )
        .unwrap();
        let mut child = Process::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("dbus-daemon is available");
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        Self {
            child,
            address: line.trim().to_owned(),
            _dir: TempDir(dir),
        }
    }

    async fn connect(&self) -> zbus::Connection {
        zbus::connection::Builder::address(self.address.as_str())
            .unwrap()
            .build()
            .await
            .unwrap()
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Every read goes to the watcher: a cached property would hide what it
/// actually serves.
async fn watcher(connection: &zbus::Connection) -> zbus::Proxy<'static> {
    zbus::proxy::Builder::new(connection)
        .destination(BUS_NAME)
        .unwrap()
        .path(OBJECT_PATH)
        .unwrap()
        .interface(BUS_NAME)
        .unwrap()
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await
        .unwrap()
}

fn wait_for(events: &mpsc::Receiver<WatcherEvent>, want: impl Fn(&WatcherEvent) -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if let Ok(event) = events.recv_timeout(Duration::from_millis(100))
            && want(&event)
        {
            return;
        }
    }
    panic!("the watcher never reported the expected event");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn items_and_hosts_register_and_leave_with_their_client() {
    let bus = PrivateBus::start();
    let server = bus.connect().await;
    let (sender, events) = mpsc::channel();
    tokio::spawn(async move {
        let _ = serve_on(&server, move |e| {
            let _ = sender.send(e);
        })
        .await;
    });
    wait_for(&events, |e| *e == WatcherEvent::Serving);

    // A host subscribes to the item signals, as Gnosix's tray does.
    let host = bus.connect().await;
    let host_watcher = watcher(&host).await;
    let mut registered = host_watcher
        .receive_signal("StatusNotifierItemRegistered")
        .await
        .unwrap();
    let mut unregistered = host_watcher
        .receive_signal("StatusNotifierItemUnregistered")
        .await
        .unwrap();
    let _: () = host_watcher
        .call(
            "RegisterStatusNotifierHost",
            &("org.kde.StatusNotifierHost-1"),
        )
        .await
        .unwrap();
    let hosted: bool = host_watcher
        .get_property("IsStatusNotifierHostRegistered")
        .await
        .unwrap();
    assert!(hosted);

    // An application registers by object path, as libappindicator does.
    let app = bus.connect().await;
    let app_name = app.unique_name().unwrap().to_string();
    let _: () = watcher(&app)
        .await
        .call(
            "RegisterStatusNotifierItem",
            &("/org/ayatana/NotificationItem/app"),
        )
        .await
        .unwrap();
    let want = format!("{app_name}/org/ayatana/NotificationItem/app");
    let signal = tokio::time::timeout(Duration::from_secs(5), registered.next())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(signal.body().deserialize::<String>().unwrap(), want);
    let items: Vec<String> = host_watcher
        .get_property("RegisteredStatusNotifierItems")
        .await
        .unwrap();
    assert_eq!(items, vec![want.clone()]);

    // The application leaves: its item goes with it.
    drop(app);
    let signal = tokio::time::timeout(Duration::from_secs(5), unregistered.next())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(signal.body().deserialize::<String>().unwrap(), want);
    let fresh = watcher(&host).await;
    let items: Vec<String> = fresh
        .get_property("RegisteredStatusNotifierItems")
        .await
        .unwrap();
    assert!(items.is_empty());

    // A second watcher never displaces the first.
    let second = bus.connect().await;
    let refused = serve_on(&second, |_| {}).await;
    assert!(matches!(
        refused,
        Err(ServeError::NameTaken { owner: Some(_) })
    ));
}
