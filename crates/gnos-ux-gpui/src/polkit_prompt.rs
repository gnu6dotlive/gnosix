//! Agnosix M3/Q11: the polkit authentication prompt (pure state machine).
//!
//! A requesting application asks for an administrator action; the prompt
//! shows the app, the action and its identifier. Three wrong passwords start
//! a 15 s cooldown with a countdown; during the cooldown submission and the
//! button are refused. Cancel or Escape dismisses it. Native authentication
//! is the authority; this model is the prompt's contract.

use std::time::{Duration, Instant};

pub const ATTEMPTS: u8 = 3;
pub const COOLDOWN_MS: u64 = 15_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PolkitResult {
    /// Still open.
    Pending,
    /// Correct password: the prompt closes and the action is granted.
    Granted,
    /// Wrong password or cooling down.
    Refused,
    /// Cancelled (button or Escape).
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolkitRequest {
    pub app: String,
    pub action: String,
    pub id: String,
}

impl PolkitRequest {
    pub fn lab() -> Self {
        Self {
            app: "Labo".to_owned(),
            action: "Installer un paquet système".to_owned(),
            id: "org.gnosix.lab.install".to_owned(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PolkitPrompt {
    pub request: PolkitRequest,
    expected: String,
    fails: u8,
    cooldown_until: Option<Instant>,
    open: bool,
}

impl PolkitPrompt {
    pub fn open(request: PolkitRequest, expected: impl Into<String>) -> Self {
        Self {
            request,
            expected: expected.into(),
            fails: 0,
            cooldown_until: None,
            open: true,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn fails(&self) -> u8 {
        self.fails
    }

    pub fn remaining_cooldown(&self, now: Instant) -> u64 {
        self.cooldown_until.map_or(0, |until| {
            if until > now {
                ((until - now).as_millis() as u64).div_ceil(1000)
            } else {
                0
            }
        })
    }

    pub fn cooling(&self, now: Instant) -> bool {
        self.remaining_cooldown(now) > 0
    }

    /// The live message: cooldown countdown, wrong-password attempts, or
    /// empty before the first failure.
    pub fn message(&self, now: Instant) -> String {
        let rem = self.remaining_cooldown(now);
        if rem > 0 {
            format!(
                "{}{rem} s.",
                gnos_i18n::t("Too many attempts. Try again in ")
            )
        } else if self.fails > 0 {
            format!(
                "{} — {}{} / {}",
                gnos_i18n::t("Wrong password"),
                gnos_i18n::t("attempt "),
                self.fails,
                ATTEMPTS
            )
        } else {
            String::new()
        }
    }

    /// Submit an already-checked password result (the native authority:
    /// PAM, a polkit agent, or the lab's simulated check). During a cooldown
    /// the submission is ignored; `ok` grants and closes; a refusal counts
    /// and, at three, starts the 15 s cooldown.
    pub fn submit_with(&mut self, now: Instant, ok: bool) -> PolkitResult {
        if !self.open {
            return PolkitResult::Cancelled;
        }
        if self.cooling(now) {
            return PolkitResult::Refused;
        }
        if ok {
            self.open = false;
            self.fails = 0;
            self.cooldown_until = None;
            return PolkitResult::Granted;
        }
        self.fails += 1;
        if self.fails >= ATTEMPTS {
            self.cooldown_until = Some(now + Duration::from_millis(COOLDOWN_MS));
        }
        PolkitResult::Refused
    }

    /// Submit a password against the prompt's expected password (the lab
    /// contract; the scene uses `submit_with` and the real authority).
    pub fn submit(&mut self, now: Instant, password: &str) -> PolkitResult {
        let ok = password == self.expected;
        self.submit_with(now, ok)
    }

    pub fn is_lab(&self) -> bool {
        self.request.id == "org.gnosix.lab.install"
    }

    /// Called once a tick: when the cooldown elapses, attempts reset so the
    /// next try is a full set again (the mockup's `polkitTick`).
    pub fn tick(&mut self, now: Instant) -> bool {
        if let Some(until) = self.cooldown_until
            && now >= until
        {
            self.cooldown_until = None;
            self.fails = 0;
            return true;
        }
        false
    }

    pub fn cancel(&mut self) {
        self.open = false;
        self.fails = 0;
        self.cooldown_until = None;
    }

    /// Escape closes the prompt (cancel).
    pub fn escape(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.cancel();
        true
    }
}

/// Real native authentication for the prompt: PAM through the system
/// `libpam` with the local user and the lock service (which includes the
/// system login stack, `pam_unix`). The password never leaves this process;
/// the scene only receives the boolean result. Uses the C ABI directly so
/// the shell does not need bindgen/libclang.
#[cfg(unix)]
pub fn verify_system_password(password: &str) -> bool {
    use std::ffi::{CString, c_char, c_int, c_void};
    use std::ptr::null_mut;

    #[repr(C)]
    struct PamMessage {
        msg_style: c_int,
        msg: *const c_char,
    }
    #[repr(C)]
    struct PamResponse {
        resp: *mut c_char,
        resp_retcode: c_int,
    }
    type ConvFn = unsafe extern "C" fn(
        c_int,
        *mut *const PamMessage,
        *mut *mut PamResponse,
        *mut c_void,
    ) -> c_int;
    #[repr(C)]
    struct PamConv {
        conv: Option<ConvFn>,
        appdata_ptr: *mut c_void,
    }
    #[link(name = "pam")]
    unsafe extern "C" {
        fn pam_start(
            service: *const c_char,
            user: *const c_char,
            conv: *const PamConv,
            handle: *mut *mut c_void,
        ) -> c_int;
        fn pam_authenticate(handle: *mut c_void, flags: c_int) -> c_int;
        fn pam_acct_mgmt(handle: *mut c_void, flags: c_int) -> c_int;
        fn pam_end(handle: *mut c_void, status: c_int) -> c_int;
        fn malloc(size: usize) -> *mut c_void;
        fn free(pointer: *mut c_void);
    }
    unsafe extern "C" fn converse(
        num_msg: c_int,
        msg: *mut *const PamMessage,
        resp: *mut *mut PamResponse,
        appdata: *mut c_void,
    ) -> c_int {
        unsafe {
            if num_msg <= 0 || msg.is_null() || resp.is_null() || appdata.is_null() {
                return 5; // PAM_CONV_ERR
            }
            let password = &*(appdata as *const CString);
            let n = num_msg as usize;
            let array = malloc(n * std::mem::size_of::<PamResponse>()) as *mut PamResponse;
            if array.is_null() {
                return 5;
            }
            for index in 0..n {
                let message = *msg.add(index);
                if message.is_null() {
                    continue;
                }
                let style = (*message).msg_style;
                let response = if style == 3 || style == 4 {
                    // PAM_ERROR_MSG / PAM_TEXT_INFO: no response.
                    null_mut()
                } else {
                    let bytes = password.as_bytes_with_nul();
                    let buffer = malloc(bytes.len()) as *mut u8;
                    if buffer.is_null() {
                        for i in 0..index {
                            let p = (*array.add(i)).resp;
                            if !p.is_null() {
                                free(p as *mut c_void);
                            }
                        }
                        free(array as *mut c_void);
                        return 5;
                    }
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len());
                    buffer as *mut c_char
                };
                *array.add(index) = PamResponse {
                    resp: response,
                    resp_retcode: 0,
                };
            }
            *resp = array;
            0
        }
    }
    let Ok(user) = std::env::var("USER") else {
        return false;
    };
    let service =
        std::env::var("GNOSIX_POLKIT_PAM_SERVICE").unwrap_or_else(|_| "gnosix-lock".to_owned());
    let (Ok(user_c), Ok(service_c), Ok(password_c)) = (
        CString::new(user),
        CString::new(service),
        CString::new(password),
    ) else {
        return false;
    };
    let conv = PamConv {
        conv: Some(converse),
        appdata_ptr: &password_c as *const CString as *mut c_void,
    };
    let mut handle: *mut c_void = null_mut();
    let started = unsafe { pam_start(service_c.as_ptr(), user_c.as_ptr(), &conv, &mut handle) };
    if started != 0 || handle.is_null() {
        return false;
    }
    let authenticated = unsafe { pam_authenticate(handle, 0) };
    let account = if authenticated == 0 {
        unsafe { pam_acct_mgmt(handle, 0) }
    } else {
        1
    };
    unsafe {
        pam_end(handle, if account == 0 { 0 } else { authenticated });
    }
    authenticated == 0 && account == 0
}

#[cfg(not(unix))]
pub fn verify_system_password(_password: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_wrong_passwords_start_a_fifteen_second_cooldown_then_reset() {
        let start = Instant::now();
        let mut prompt = PolkitPrompt::open(PolkitRequest::lab(), "ardoise");
        assert!(prompt.is_open());
        assert_eq!(prompt.submit(start, "wrong"), PolkitResult::Refused);
        assert_eq!(prompt.fails(), 1);
        assert!(prompt.message(start).contains("1 / 3"));
        assert_eq!(prompt.submit(start, "nope"), PolkitResult::Refused);
        assert_eq!(prompt.submit(start, "still"), PolkitResult::Refused);
        assert_eq!(prompt.fails(), 3);
        assert_eq!(prompt.remaining_cooldown(start), 15);
        assert!(prompt.cooling(start));
        assert!(prompt.message(start).contains("15"));
        // During the cooldown even the right password is refused.
        assert_eq!(prompt.submit(start, "ardoise"), PolkitResult::Refused);
        assert!(!prompt.tick(start + Duration::from_secs(10)));
        assert_eq!(
            prompt.remaining_cooldown(start + Duration::from_secs(10)),
            5
        );
        assert!(prompt.tick(start + Duration::from_secs(15)));
        assert_eq!(prompt.fails(), 0);
        assert_eq!(
            prompt.submit(start + Duration::from_secs(15), "ardoise"),
            PolkitResult::Granted
        );
        assert!(!prompt.is_open());
    }

    #[test]
    fn cancel_and_escape_dismiss_the_prompt() {
        let mut prompt = PolkitPrompt::open(PolkitRequest::lab(), "ardoise");
        prompt.submit(Instant::now(), "wrong");
        prompt.cancel();
        assert!(!prompt.is_open());
        assert_eq!(prompt.fails(), 0);
        let mut prompt = PolkitPrompt::open(PolkitRequest::lab(), "ardoise");
        assert!(prompt.escape());
        assert!(!prompt.is_open());
        assert!(!prompt.escape());
    }
}
