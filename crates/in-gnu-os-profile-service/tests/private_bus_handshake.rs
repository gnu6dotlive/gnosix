//! DEFAULT-PROFILE-BOOTSTRAP Phase 3: the first-boot handshake on a private
//! `dbus-daemon`.
//!
//! The real `in-gnu-os-profiled` binary starts on an absent store, provisions
//! it and serves the profile boundary; the real `ProfileClient` authenticates
//! that authority by pidfd and reads the snapshot, which projects into the
//! scene's preferences. A minimal `org.freedesktop.systemd1` stand-in on the
//! same private bus answers `GetUnitByPIDFD` from the pid the bus itself
//! pinned: the authority's process is `in-gnu-os-profiles.service`, this test
//! process is `gnos-ux-scene.service`. The operator's session bus, systemd
//! and profile store are never touched.
//!
//! The seed is whatever the binary resolves (`/usr/share/gnosix/...` when
//! installed, else the built-in default): every assertion compares against
//! the store the binary wrote, not against a seed's content.

use gnos_ux_profile_client::{
    BUS_NAME, BarApplyState, KeyboardPreference, KeyboardProjectionOutcome, ProfileClient,
    ProfileVersion, SetKeyboardPreference,
};
use in_gnu_os_desktop_profiles::{DesktopProfileId, DesktopProfileStore, ProfileLoadOutcome};
use in_gnu_os_output_identity::FilesystemOutputIdentityStore;
use in_gnu_os_settings_read_model::EffectiveProductPreferences;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read},
    os::fd::{AsFd, AsRawFd},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use zbus::zvariant::{OwnedFd, OwnedObjectPath};

const SCENE_UNIT: &str = "gnos-ux-scene.service";
const AUTHORITY_UNIT: &str = "in-gnu-os-profiles.service";
const IMPOSTOR_UNIT: &str = "impostor.service";
const PROFILE_ID: [u8; 16] = [0x42; 16];

struct TempDir(PathBuf);
impl TempDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "gnosix-profile-handshake-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A `dbus-daemon` only this test can see.
struct PrivateBus {
    child: Child,
    address: String,
}

impl PrivateBus {
    fn start(dir: &Path) -> Self {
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
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
    <allow own="*"/>
  </policy>
</busconfig>"#,
                dir.display()
            ),
        )
        .unwrap();
        let mut child = Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("dbus-daemon is required by this gate (it is never skipped)");
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        Self {
            child,
            address: line.trim().to_owned(),
        }
    }

    /// The scene side's connection. Every call it makes fails after a bounded
    /// wait, so a silent authority fails this gate instead of hanging it.
    fn connect(&self) -> zbus::blocking::Connection {
        zbus::blocking::connection::Builder::address(self.address.as_str())
            .unwrap()
            .method_timeout(Duration::from_secs(15))
            .build()
            .unwrap()
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Which unit each process belongs to, as the stand-in reports it.
#[derive(Default)]
struct Units {
    by_pid: HashMap<u32, &'static str>,
}

fn unit_path(unit: &str) -> OwnedObjectPath {
    let escaped: String = unit
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                (b as char).to_string()
            } else {
                format!("_{b:02x}")
            }
        })
        .collect();
    OwnedObjectPath::try_from(format!("/org/freedesktop/systemd1/unit/{escaped}")).unwrap()
}

fn invocation_of(unit: &str) -> Vec<u8> {
    let mut id = [0u8; 16];
    for (i, b) in unit.bytes().enumerate() {
        id[i % 16] ^= b;
    }
    id[0] |= 1;
    id.to_vec()
}

/// The pid a pidfd refers to, from this process's own fd table.
fn pid_of(fd: &OwnedFd) -> Option<u32> {
    let raw = fd.as_fd().as_raw_fd();
    std::fs::read_to_string(format!("/proc/self/fdinfo/{raw}"))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("Pid:"))
        .and_then(|pid| pid.trim().parse().ok())
}

struct Manager(Arc<Mutex<Units>>);

#[zbus::interface(name = "org.freedesktop.systemd1.Manager")]
impl Manager {
    #[zbus(name = "GetUnitByPIDFD")]
    fn get_unit_by_pidfd(
        &self,
        pidfd: OwnedFd,
    ) -> zbus::fdo::Result<(OwnedObjectPath, String, Vec<u8>)> {
        let pid =
            pid_of(&pidfd).ok_or_else(|| zbus::fdo::Error::InvalidArgs("not a pidfd".into()))?;
        let unit = *self
            .0
            .lock()
            .unwrap()
            .by_pid
            .get(&pid)
            .ok_or_else(|| zbus::fdo::Error::Failed(format!("no unit for pid {pid}")))?;
        Ok((unit_path(unit), unit.to_owned(), invocation_of(unit)))
    }
}

struct Unit(&'static str);

#[zbus::interface(name = "org.freedesktop.systemd1.Unit")]
impl Unit {
    #[zbus(property, name = "InvocationID")]
    fn invocation_id(&self) -> Vec<u8> {
        invocation_of(self.0)
    }
}

/// The systemd stand-in, owning `org.freedesktop.systemd1` on the private bus.
fn systemd(bus: &PrivateBus, units: Arc<Mutex<Units>>) -> zbus::blocking::Connection {
    let mut builder = zbus::blocking::connection::Builder::address(bus.address.as_str())
        .unwrap()
        .name("org.freedesktop.systemd1")
        .unwrap()
        .serve_at("/org/freedesktop/systemd1", Manager(units))
        .unwrap();
    for unit in [SCENE_UNIT, AUTHORITY_UNIT, IMPOSTOR_UNIT] {
        builder = builder.serve_at(unit_path(unit), Unit(unit)).unwrap();
    }
    builder.build().unwrap()
}

/// The real authority binary, on the private bus, with its own stores.
struct Authority(Child);
impl Drop for Authority {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn start_authority(bus: &PrivateBus, root: &Path, profiles: &Path, identities: &Path) -> Authority {
    let child = Command::new(env!("CARGO_BIN_EXE_in-gnu-os-profiled"))
        .arg("--profile-directory")
        .arg(profiles)
        .arg("--identity-directory")
        .arg(identities)
        .arg("--profile-id")
        .arg(hex(&PROFILE_ID))
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        // Never the operator's compositor: run from a live session, the
        // authority would otherwise project a keyboard write onto it.
        .env_remove("HYPRLAND_INSTANCE_SIGNATURE")
        .current_dir(root)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("in-gnu-os-profiled starts");
    Authority(child)
}

/// Wait for the authority to own its name; fail with its own words if it
/// exits first.
fn await_authority(bus: &zbus::blocking::Connection, authority: &mut Authority) {
    let dbus = zbus::blocking::fdo::DBusProxy::new(bus).unwrap();
    let name = zbus::names::BusName::try_from(BUS_NAME).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if dbus.name_has_owner(name.clone()).unwrap_or(false) {
            return;
        }
        if let Some(status) = authority.0.try_wait().unwrap() {
            let mut stderr = String::new();
            if let Some(mut pipe) = authority.0.stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            panic!("the authority exited before serving ({status}): {stderr}");
        }
        assert!(
            Instant::now() < deadline,
            "the authority never took {BUS_NAME}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "host-native: pidfd authentication needs a dbus-daemon whose credentials carry \
            ProcessFD (dbus >= 1.15); run by `cargo xtask native` (test-profile-handshake)"]
fn first_boot_handshake_reaches_the_scene_preferences_over_a_private_bus() {
    let root = TempDir::new();
    let profiles = root.0.join("profiles");
    let identities = root.0.join("identities");
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::create_dir_all(&identities).unwrap();
    let store =
        || DesktopProfileStore::new(&profiles, FilesystemOutputIdentityStore::new(&identities));
    assert!(
        matches!(store().load().unwrap(), ProfileLoadOutcome::Absent),
        "precondition: first boot, no profile store"
    );

    let bus_dir = root.0.join("bus");
    std::fs::create_dir_all(&bus_dir).unwrap();
    let bus = PrivateBus::start(&bus_dir);
    let units = Arc::new(Mutex::new(Units::default()));
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(std::process::id(), SCENE_UNIT);
    let _systemd = systemd(&bus, units.clone());

    let mut authority = start_authority(&bus, &root.0, &profiles, &identities);
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(authority.0.id(), AUTHORITY_UNIT);
    let connection = bus.connect();
    await_authority(&connection, &mut authority);

    // The binary provisioned the absent store with the deployment's profile.
    let ProfileLoadOutcome::Current { document, .. } = store().load().unwrap() else {
        panic!("the authority did not bootstrap the absent store");
    };
    assert_eq!(document.profiles.len(), 1);
    assert_eq!(
        document.profiles[0].id,
        DesktopProfileId::from_bytes(PROFILE_ID)
    );

    // The scene's client authenticates the authority and reads it.
    let client = ProfileClient::from_connection(connection.clone());
    let snapshot = client.read().expect("authenticated profile read");
    assert_eq!(
        snapshot.profile_id,
        DesktopProfileId::from_bytes(PROFILE_ID)
    );
    let ProfileVersion::Current { revision, .. } = snapshot.version else {
        panic!(
            "the snapshot carries no current version: {:?}",
            snapshot.version
        );
    };
    assert_eq!(revision, document.revision);

    // The scene projects it: its Bar preferences now come from the profile.
    let mut effective = EffectiveProductPreferences::default();
    in_gnu_os_settings_read_model::apply_bar_projection(&mut effective, Some(&snapshot));
    assert_eq!(effective.bar_edge, Some(snapshot.effective_edge()));
    assert_eq!(effective.profile_revision, Some(revision));
    assert_eq!(
        effective.identity_revision,
        Some(snapshot.identity_revision)
    );
    assert_eq!(effective.bar_overrides, snapshot.preferences);

    // The handshake is real in both directions. An owner that is not the
    // authority's unit is not trusted by the client...
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(authority.0.id(), IMPOSTOR_UNIT);
    let refused = client.read().expect_err("an impostor authority is refused");
    assert!(refused.contains("untrusted profile authority"), "{refused}");

    // ...and a caller that is not the scene's unit is refused by the service.
    {
        let mut units = units.lock().unwrap();
        units.by_pid.insert(authority.0.id(), AUTHORITY_UNIT);
        units.by_pid.insert(std::process::id(), IMPOSTOR_UNIT);
    }
    let refused = client.read().expect_err("a foreign caller is refused");
    assert!(refused.contains("caller refused"), "{refused}");
}

#[test]
#[ignore = "host-native: pidfd authentication needs a dbus-daemon whose credentials carry \
            ProcessFD (dbus >= 1.15), and validation needs xkbcli; run by `cargo xtask native` \
            (test-profile-handshake)"]
fn a_settings_keyboard_write_is_validated_committed_and_projected_over_a_private_bus() {
    let root = TempDir::new();
    let profiles = root.0.join("profiles");
    let identities = root.0.join("identities");
    std::fs::create_dir_all(&profiles).unwrap();
    std::fs::create_dir_all(&identities).unwrap();
    let store =
        || DesktopProfileStore::new(&profiles, FilesystemOutputIdentityStore::new(&identities));
    let durable_keyboard = || {
        let ProfileLoadOutcome::Current { document, .. } = store().load().unwrap() else {
            panic!("the profile store is not current");
        };
        document.profiles[0].preferences.keyboard.clone()
    };

    let bus_dir = root.0.join("bus");
    std::fs::create_dir_all(&bus_dir).unwrap();
    let bus = PrivateBus::start(&bus_dir);
    let units = Arc::new(Mutex::new(Units::default()));
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(std::process::id(), SCENE_UNIT);
    let _systemd = systemd(&bus, units.clone());
    let mut authority = start_authority(&bus, &root.0, &profiles, &identities);
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(authority.0.id(), AUTHORITY_UNIT);
    let connection = bus.connect();
    await_authority(&connection, &mut authority);

    let client = ProfileClient::from_connection(connection.clone());
    let before = client.read_keyboard().expect("authenticated keyboard read");
    assert_eq!(before.keyboard, None, "the shipped seed has no keyboard");
    let write = |request_id: u8, layout: &str, variant: Option<&str>| {
        let current = client.read_keyboard().unwrap();
        client.set_keyboard_once(&SetKeyboardPreference {
            request_id: [request_id; 16],
            epoch: current.epoch,
            profile_id: current.profile_id,
            expected: current.version,
            keyboard: Some(
                KeyboardPreference::parse(layout, variant, Vec::<String>::new()).unwrap(),
            ),
        })
    };

    // A well-formed name that does not compile against xkb never becomes durable.
    let refused = write(1, "zz", None);
    assert_eq!(refused.state, BarApplyState::Failed);
    assert!(
        matches!(
            refused.receipt.as_ref().and_then(|r| r.compositor.clone()),
            Some(KeyboardProjectionOutcome::Refused { .. })
        ),
        "{refused:?}"
    );
    assert_eq!(client.read_keyboard().unwrap(), before);
    assert_eq!(durable_keyboard(), None);

    // A layout that compiles is committed. This authority has no compositor,
    // so the projection says so; it never reports a write it did not make.
    let applied = write(2, "ca", Some("fr"));
    assert_eq!(applied.state, BarApplyState::Applied, "{applied:?}");
    let compositor = applied.receipt.unwrap().compositor;
    assert!(
        matches!(
            &compositor,
            Some(KeyboardProjectionOutcome::Refused { reason })
                if reason.contains("HYPRLAND_INSTANCE_SIGNATURE")
        ),
        "{compositor:?}"
    );
    let ca_fr = KeyboardPreference::parse("ca", Some("fr"), Vec::<String>::new()).unwrap();
    assert_eq!(durable_keyboard(), Some(ca_fr.clone()));
    assert_eq!(
        client.read_keyboard().unwrap().keyboard,
        Some(ca_fr.clone())
    );

    // A caller outside the scene's unit cannot write.
    let current = client.read_keyboard().unwrap();
    units
        .lock()
        .unwrap()
        .by_pid
        .insert(std::process::id(), IMPOSTOR_UNIT);
    let foreign = client.set_keyboard_once(&SetKeyboardPreference {
        request_id: [3; 16],
        epoch: current.epoch,
        profile_id: current.profile_id,
        expected: current.version,
        keyboard: None,
    });
    assert_eq!(foreign.state, BarApplyState::Unavailable, "{foreign:?}");
    assert_eq!(durable_keyboard(), Some(ca_fr));
}
