//! Real ScreenCast portal + PipeWire consumer for the Q11 sharing surface.
//!
//! Asks `org.freedesktop.portal.ScreenCast` for the chosen source (output,
//! window or screen area -> monitor), opens the portal's PipeWire remote and
//! consumes the returned node with `pipewiresrc` in `gst-launch-1.0`. A video
//! share records to WebM under `$XDG_VIDEOS_DIR`; a plain share consumes the
//! frames to a fakesink while the indicator stands. Stopping the share kills
//! the GStreamer consumer and lets the portal session close.

use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use ashpd::desktop::PersistMode;
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};

use crate::capture_share::ShareSource;

static STREAM_PID: AtomicI32 = AtomicI32::new(0);
static GENERATION: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
}

/// The GStreamer arguments for consuming one portal PipeWire stream.
pub fn gst_pipeline(node_id: u32, fd: i32, video: bool, output: &str) -> String {
    let source = format!("pipewiresrc fd={fd} path={node_id} do-timestamp=true");
    if video {
        format!(
            "{source} ! videoconvert ! videorate ! vp8enc deadline=1 ! webmmux ! filesink location=\"{output}\""
        )
    } else {
        format!(
            "{source} ! videoconvert ! videoscale ! video/x-raw,width=64,height=36 ! fakesink sync=false"
        )
    }
}

fn portal_source(source: ShareSource) -> ashpd::enumflags2::BitFlags<SourceType> {
    match source {
        ShareSource::Output | ShareSource::Zone => SourceType::Monitor.into(),
        ShareSource::Window => SourceType::Window.into(),
    }
}

fn videos_path() -> String {
    let dir = std::env::var_os("XDG_VIDEOS_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join("Videos"))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp/opencode"));
    let _ = std::fs::create_dir_all(&dir);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    dir.join(format!("gnosix-capture-{secs}.webm"))
        .to_string_lossy()
        .into_owned()
}

/// Start one real ScreenCast session on a worker thread. Replaces any
/// previous consumer first.
pub fn start(source: ShareSource, video: bool) {
    stop();
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    println!(
        "GNOS_UX_Q11 surface=screencast state=portal_request source={source:?} video={video} generation={generation}"
    );
    std::thread::spawn(move || {
        if let Err(error) = run(source, video, generation) {
            println!(
                "GNOS_UX_Q11 surface=screencast source={source:?} video={video} outcome=failed detail={error}"
            );
        }
    });
}

fn current(generation: u64) -> bool {
    GENERATION.load(Ordering::SeqCst) == generation
}

fn run(source: ShareSource, video: bool, generation: u64) -> Result<(), String> {
    let output = videos_path();
    let pipeline_output = output.clone();
    // zbus picks its tokio backend when a tokio runtime is active on this
    // thread; the portal Request/Response signals need that runtime to be
    // driven while `block_on` waits (pollster alone stalled CreateSession).
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("portal runtime: {error}"))?;
    let gst = runtime.block_on(async move {
        let proxy = Screencast::new()
            .await
            .map_err(|error| format!("portal screencast: {error}"))?;
        if !current(generation) {
            return Err("cancelled".to_owned());
        }
        let session = proxy
            .create_session(Default::default())
            .await
            .map_err(|error| format!("create session: {error}"))?;
        if !current(generation) {
            return Err("cancelled".to_owned());
        }
        let options = SelectSourcesOptions::default()
            .set_sources(portal_source(source))
            .set_multiple(false)
            .set_cursor_mode(CursorMode::Embedded)
            .set_persist_mode(PersistMode::DoNot);
        proxy
            .select_sources(&session, options)
            .await
            .map_err(|error| format!("select sources: {error}"))?;
        let streams = proxy
            .start(&session, None, Default::default())
            .await
            .map_err(|error| format!("start request: {error}"))?
            .response()
            .map_err(|error| format!("portal refused: {error}"))?;
        if !current(generation) {
            return Err("cancelled".to_owned());
        }
        let Some(stream) = streams.streams().first() else {
            return Err("portal returned no stream".to_owned());
        };
        let node_id = stream.pipe_wire_node_id();
        let size = stream.size();
        let fd = proxy
            .open_pipe_wire_remote(&session, Default::default())
            .await
            .map_err(|error| format!("open PipeWire remote: {error}"))?;
        println!(
            "GNOS_UX_Q11 surface=screencast state=stream source={source:?} node={node_id} size={size:?} video={video}"
        );
        let raw_fd = fd.as_raw_fd();
        let pipeline = gst_pipeline(node_id, raw_fd, video, &pipeline_output);
        let mut command = Command::new("gst-launch-1.0");
        command
            .args(["-q", &pipeline])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: the closure only clears FD_CLOEXEC so the child inherits the
        // portal PipeWire remote descriptor; fcntl is async-signal-safe.
        unsafe {
            command.pre_exec(move || {
                const F_SETFD: i32 = 2;
                const FD_CLOEXEC: i32 = 1;
                let _ = fcntl(raw_fd, F_SETFD, 0);
                let _ = FD_CLOEXEC;
                Ok(())
            });
        }
        if !current(generation) {
            return Err("cancelled".to_owned());
        }
        let child = command
            .spawn()
            .map_err(|error| format!("gst-launch-1.0: {error}"))?;
        drop(fd);
        // Keep the portal session alive for as long as the consumer runs.
        Ok::<_, String>((child, session, node_id))
    })?;
    let (mut child, session, node_id) = gst;
    let pid = child.id();
    if !current(generation) {
        // SAFETY: kill(2) only takes the pid and signal number.
        unsafe {
            let _ = kill(pid as i32, 15);
        }
        return Err("cancelled".to_owned());
    }
    STREAM_PID.store(pid as i32, Ordering::SeqCst);
    println!(
        "GNOS_UX_Q11 surface=screencast state=pipewire_live node={node_id} pid={pid} video={video} output={output}"
    );
    let status = child.wait();
    let _ = STREAM_PID.compare_exchange(pid as i32, 0, Ordering::SeqCst, Ordering::SeqCst);
    // Closing the session and the runtime releases the portal cast.
    let _ = runtime.block_on(session.close());
    drop(runtime);
    println!("GNOS_UX_Q11 surface=screencast state=ended node={node_id} status={status:?}");
    Ok(())
}

/// Stop the GStreamer PipeWire consumer; the portal session closes when its
/// worker returns.
pub fn stop() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    let pid = STREAM_PID.swap(0, Ordering::SeqCst);
    if pid > 0 {
        // SAFETY: kill(2) only takes the pid and signal number.
        unsafe {
            let _ = kill(pid, 15);
        }
        println!("GNOS_UX_Q11 surface=screencast state=stopped pid={pid}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_pipeline_records_to_webm_and_plain_pipeline_consumes_to_fakesink() {
        let video = gst_pipeline(42, 9, true, "/tmp/out.webm");
        assert!(video.contains("pipewiresrc fd=9 path=42"));
        assert!(video.contains("vp8enc"));
        assert!(video.contains("webmmux"));
        assert!(video.contains("filesink location=\"/tmp/out.webm\""));
        let plain = gst_pipeline(42, 9, false, "/tmp/out.webm");
        assert!(plain.contains("fakesink"));
        assert!(!plain.contains("filesink"));
    }

    #[test]
    fn portal_sources_map_output_and_window() {
        let output = portal_source(ShareSource::Output);
        assert!(output.contains(SourceType::Monitor));
        let window = portal_source(ShareSource::Window);
        assert!(window.contains(SourceType::Window));
    }
}
