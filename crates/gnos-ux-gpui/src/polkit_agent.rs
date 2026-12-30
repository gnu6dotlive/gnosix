//! Native polkit authentication agent on the system bus.
//!
//! Registers `org.gnosix.PolicyKit1.Agent`'s object with the polkit Authority
//! as the session's authentication agent. `BeginAuthentication` is kept
//! pending while the native Q11 polkit prompt collects the password; PAM
//! verification happens locally, and on success the agent answers with
//! `AuthenticationAgentResponse2(uid, cookie, identity)`. Dismissal returns
//! the `org.freedesktop.PolicyKit1.Error.Cancelled` error as required by the
//! agent protocol.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use futures::channel::{mpsc as async_mpsc, oneshot};
use zbus::zvariant::OwnedValue;

pub const AGENT_PATH: &str = "/org/gnosix/PolicyKit1/AuthenticationAgent";
const AUTHORITY_DEST: &str = "org.freedesktop.PolicyKit1";
const AUTHORITY_PATH: &str = "/org/freedesktop/PolicyKit1/Authority";
const AUTHORITY_IFACE: &str = "org.freedesktop.PolicyKit1.Authority";

#[derive(Clone, Debug)]
pub struct AgentIdentity {
    pub kind: String,
    pub details: HashMap<String, OwnedValue>,
}

#[derive(Clone, Debug)]
pub struct AgentPrompt {
    pub action_id: String,
    pub message: String,
    pub icon_name: String,
    pub details: HashMap<String, String>,
    pub cookie: String,
}

#[derive(Clone, Debug)]
pub enum AgentEvent {
    Begin(AgentPrompt),
    /// polkitd gave up on this cookie (the requesting application exited).
    Cancelled {
        cookie: String,
    },
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.PolicyKit1.Error")]
enum AgentError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Cancelled(String),
    Failed(String),
}

type IdentityWire = (String, HashMap<String, OwnedValue>);

struct AgentServer {
    tx: async_mpsc::UnboundedSender<AgentEvent>,
}

#[zbus::interface(name = "org.freedesktop.PolicyKit1.AuthenticationAgent")]
impl AgentServer {
    #[allow(clippy::too_many_arguments)]
    async fn begin_authentication(
        &self,
        action_id: String,
        message: String,
        icon_name: String,
        details: HashMap<String, String>,
        cookie: String,
        identities: Vec<IdentityWire>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> Result<(), AgentError> {
        let Some((kind, identity_details)) = identities.into_iter().next() else {
            return Err(AgentError::Failed(
                "polkit request carried no identity".to_owned(),
            ));
        };
        let identity: IdentityWire = (kind, identity_details);
        let (responder, answer) = oneshot::channel::<bool>();
        pending()
            .lock()
            .expect("pending lock")
            .insert(cookie.clone(), responder);
        let _ = self.tx.unbounded_send(AgentEvent::Begin(AgentPrompt {
            action_id,
            message,
            icon_name,
            details,
            cookie: cookie.clone(),
        }));
        let accepted = answer.await.unwrap_or(false);
        pending().lock().expect("pending lock").remove(&cookie);
        if !accepted {
            println!("GNOS_UX_POLKIT_AGENT action={} outcome=cancelled", cookie);
            return Err(AgentError::Cancelled(
                "Authentication was dismissed by the user".to_owned(),
            ));
        }
        let proxy = zbus::Proxy::new(connection, AUTHORITY_DEST, AUTHORITY_PATH, AUTHORITY_IFACE)
            .await
            .map_err(AgentError::ZBus)?;
        let result: Result<(), zbus::Error> = proxy
            .call(
                "AuthenticationAgentResponse2",
                &(current_uid(), cookie.clone(), identity),
            )
            .await;
        match result {
            Ok(()) => {
                println!("GNOS_UX_POLKIT_AGENT action={} outcome=answered", cookie);
                Ok(())
            }
            Err(error) => {
                println!(
                    "GNOS_UX_POLKIT_AGENT action={} outcome=response_failed detail={error}",
                    cookie
                );
                Err(AgentError::Failed(error.to_string()))
            }
        }
    }

    async fn cancel_authentication(&self, cookie: String) {
        respond_to_cookie(&cookie, false);
        let _ = self.tx.unbounded_send(AgentEvent::Cancelled { cookie });
    }
}

type PendingMap = Mutex<HashMap<String, oneshot::Sender<bool>>>;

fn pending() -> &'static PendingMap {
    static PENDING: OnceLock<PendingMap> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashMap::new()))
}

fn respond_to_cookie(cookie: &str, accepted: bool) -> bool {
    let sender = pending().lock().expect("pending lock").remove(cookie);
    sender.is_some_and(|sender| sender.send(accepted).is_ok())
}

/// The user accepted the prompt (password verified by PAM): let polkitd
/// receive the successful authentication response.
pub fn accept(cookie: &str) -> bool {
    respond_to_cookie(cookie, true)
}

/// The user dismissed the prompt: `BeginAuthentication` returns Cancelled.
pub fn cancel(cookie: &str) -> bool {
    respond_to_cookie(cookie, false)
}

fn current_uid() -> u32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status.lines().find_map(|line| {
                let rest = line.strip_prefix("Uid:")?;
                rest.split_whitespace().nth(1)?.parse::<u32>().ok()
            })
        })
        .unwrap_or(0)
}

/// `/proc/<pid>/stat` field 22 (`starttime`, clock ticks since boot).
fn proc_start_time(stat: &str) -> Option<u64> {
    let end = stat.rfind(')')?;
    let fields = stat[end + 1..].split_whitespace().collect::<Vec<_>>();
    // After `comm)`: state is field 3, so starttime is field 22 -> index 19.
    fields.get(19)?.parse().ok()
}

fn unix_process_subject(pid: u32, start_time: u64) -> IdentityWire {
    let mut details = HashMap::new();
    if let Ok(value) = OwnedValue::try_from(zbus::zvariant::Value::U32(pid)) {
        details.insert("pid".to_owned(), value);
    }
    if let Ok(value) = OwnedValue::try_from(zbus::zvariant::Value::U64(start_time)) {
        details.insert("start-time".to_owned(), value);
    }
    ("unix-process".to_owned(), details)
}

fn locale() -> String {
    std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_MESSAGES"))
        .or_else(|_| std::env::var("LANG"))
        .ok()
        .filter(|value| !value.is_empty() && value != "C" && value != "POSIX")
        .unwrap_or_else(|| "en_US.UTF-8".to_owned())
}

fn start_agent(tx: async_mpsc::UnboundedSender<AgentEvent>) {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_io()
        .enable_time()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            println!("GNOS_UX_POLKIT_AGENT state=failed detail={error}");
            return;
        }
    };
    runtime.block_on(async move {
        let connection = match zbus::Connection::system().await {
            Ok(connection) => connection,
            Err(error) => {
                println!("GNOS_UX_POLKIT_AGENT state=unavailable detail={error}");
                return;
            }
        };
        if let Err(error) = connection
            .object_server()
            .at(AGENT_PATH, AgentServer { tx })
            .await
        {
            println!("GNOS_UX_POLKIT_AGENT state=failed detail={error}");
            return;
        }
        let pid = std::process::id();
        let start_time = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|stat| proc_start_time(&stat))
            .unwrap_or(0);
        let subject = unix_process_subject(pid, start_time);
        let locale = locale();
        let proxy = match zbus::Proxy::new(
            &connection,
            AUTHORITY_DEST,
            AUTHORITY_PATH,
            AUTHORITY_IFACE,
        )
        .await
        {
            Ok(proxy) => proxy,
            Err(error) => {
                println!("GNOS_UX_POLKIT_AGENT state=failed detail={error}");
                return;
            }
        };
        let registered: Result<(), zbus::Error> = proxy
            .call(
                "RegisterAuthenticationAgent",
                &(subject, locale, AGENT_PATH),
            )
            .await;
        match registered {
            Ok(()) => println!(
                "GNOS_UX_POLKIT_AGENT state=registered path={AGENT_PATH} pid={pid} start_time={start_time}"
            ),
            Err(error) => {
                println!("GNOS_UX_POLKIT_AGENT state=register_failed detail={error}");
                return;
            }
        }
        // Keep the connection and the runtime alive for the shell's life.
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        }
    });
}

/// Start the system-bus agent once per process; the returned receiver feeds
/// the Q11 modal in the scene.
pub fn ensure_agent_server() -> Option<async_mpsc::UnboundedReceiver<AgentEvent>> {
    static OWNER: OnceLock<Mutex<Option<async_mpsc::UnboundedReceiver<AgentEvent>>>> =
        OnceLock::new();
    let cell = OWNER.get_or_init(|| {
        let (tx, rx) = async_mpsc::unbounded();
        std::thread::spawn(move || start_agent(tx));
        Mutex::new(Some(rx))
    });
    match cell.lock() {
        Ok(mut guard) => guard.take(),
        Err(poisoned) => poisoned.into_inner().take(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proc_start_time_reads_field_22_even_when_comm_has_spaces() {
        let stat =
            "123 (gnos ux scene) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 999888 20 21";
        assert_eq!(proc_start_time(stat), Some(999_888));
        assert_eq!(proc_start_time("broken"), None);
    }

    #[test]
    fn subject_carries_pid_and_start_time_as_u32_and_u64() {
        let (kind, details) = unix_process_subject(4242, 777);
        assert_eq!(kind, "unix-process");
        assert_eq!(details.len(), 2);
        assert_eq!(u32::try_from(details.get("pid").unwrap()).ok(), Some(4242));
        assert_eq!(
            u64::try_from(details.get("start-time").unwrap()).ok(),
            Some(777)
        );
    }

    #[test]
    fn dismissing_a_unknown_cookie_is_harmless() {
        assert!(!accept("no-such-cookie"));
        assert!(!cancel("no-such-cookie"));
    }
}
