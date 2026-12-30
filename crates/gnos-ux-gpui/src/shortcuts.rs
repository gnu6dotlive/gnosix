//! S-006 / ADR-025: the shortcut registry and the signed block Gnosix writes
//! in `hyprland.conf`.
//!
//! Native port of the mockup's pure controls table (`gnu6/desk`
//! `src/controls/controls.js`): one versioned registry of actions (shell,
//! dispatch, launch, command, macro), binds by chord, the signed block
//! `# gnosix:begin rev=N sha256=H … # gnosix:end`, the drift guard against
//! the binds Hyprland loads (`owned`, `adopted`, `external`, `conflict`,
//! `missing`) and the two answers to a drift row (adopt, release). A hand
//! edit breaks the signature: it is shown and offered for import, never
//! silently overwritten. Pure: no file is written here.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const MOD_ORDER: [Mod; 4] = [Mod::Super, Mod::Ctrl, Mod::Alt, Mod::Shift];
pub const STATES: [DriftState; 5] = [
    DriftState::Owned,
    DriftState::Adopted,
    DriftState::External,
    DriftState::Conflict,
    DriftState::Missing,
];
pub const RECEIPTS_KEPT: usize = 6;

/// ADR-027: infrastructure bind of the window → card hold gesture. It lives
/// in the signed block's config lines (not the SUR-012 shortcut table: no
/// new control), and the desk's drift ignores it as a known shell bind.
pub const WINDOW_CARD_BIND: &str =
    "bind = SUPER CTRL, mouse:272, exec, gnosix-window-card-helper hold";

pub fn window_card_config() -> Vec<String> {
    vec![WINDOW_CARD_BIND.to_owned()]
}

/// The groups of the table, in order (`GROUPS` in the mockup).
pub const GROUPS: [(&str, &str); 11] = [
    ("shell", "Shell"),
    ("windows", "Fenêtres"),
    ("focus", "Focus et déplacement"),
    ("workspaces", "Espaces de travail"),
    ("groups", "Groupes"),
    ("layout", "Disposition Master"),
    ("deck", "Deck"),
    ("apps", "Applications"),
    ("commands", "Commandes"),
    ("macros", "Macros"),
    ("adopted", "Adoptés de hyprland.conf"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Mod {
    Shift,
    Ctrl,
    Alt,
    Super,
}

impl Mod {
    pub fn bit(self) -> u8 {
        match self {
            Mod::Shift => 1,
            Mod::Ctrl => 4,
            Mod::Alt => 8,
            Mod::Super => 64,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mod::Super => "SUPER",
            Mod::Ctrl => "CTRL",
            Mod::Alt => "ALT",
            Mod::Shift => "SHIFT",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "SUPER" => Some(Mod::Super),
            "CTRL" => Some(Mod::Ctrl),
            "ALT" => Some(Mod::Alt),
            "SHIFT" => Some(Mod::Shift),
            _ => None,
        }
    }
}

/// The Hyprland bit of any modifier token (`MOD_BITS`).
pub fn mod_bit(name: &str) -> u8 {
    match name {
        "SHIFT" => 1,
        "CAPS" => 2,
        "CTRL" => 4,
        "ALT" => 8,
        "MOD2" => 16,
        "MOD3" => 32,
        "SUPER" => 64,
        "MOD5" => 128,
        _ => 0,
    }
}

pub fn modmask(mods: &[Mod]) -> u8 {
    mods.iter().fold(0, |m, k| m | k.bit())
}

pub fn mods_of(mask: u8) -> Vec<Mod> {
    MOD_ORDER
        .iter()
        .copied()
        .filter(|k| mask & k.bit() != 0)
        .collect()
}

pub fn chord_key(mods: &[Mod], key: &str) -> String {
    format!("{}:{}", modmask(mods), key.to_lowercase())
}

/// The human chord label (`Super + Shift + S`).
pub fn chord_label(mods: &[Mod], key: &str) -> String {
    let mut parts: Vec<String> = MOD_ORDER
        .iter()
        .copied()
        .filter(|m| mods.contains(m))
        .map(|m| {
            let mut chars = m.name().to_lowercase().chars().collect::<Vec<_>>();
            if let Some(c) = chars.first_mut() {
                *c = c.to_ascii_uppercase();
            }
            chars.into_iter().collect()
        })
        .collect();
    parts.push(key.to_owned());
    parts.join(" + ")
}

/// The bind on a chord, if the table holds one.
pub fn bind_for<'a>(reg: &'a ShortcutRegistry, mods: &[Mod], key: &str) -> Option<&'a Bind> {
    let k = chord_key(mods, key);
    reg.binds.iter().find(|b| chord_key(&b.mods, &b.key) == k)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Dispatch,
    Shell,
    Launch,
    Command,
    Macro,
    Adopted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Action {
    pub kind: ActionKind,
    pub group: String,
    pub dispatcher: String,
    pub arg: String,
    pub app: String,
    pub cmd: String,
    pub name: String,
    pub icon: String,
    pub steps: Vec<String>,
}

impl Action {
    pub fn dispatch(group: &str, dispatcher: &str, arg: &str) -> Self {
        Self {
            kind: ActionKind::Dispatch,
            group: group.to_owned(),
            dispatcher: dispatcher.to_owned(),
            arg: arg.to_owned(),
            app: String::new(),
            cmd: String::new(),
            name: String::new(),
            icon: String::new(),
            steps: Vec::new(),
        }
    }

    pub fn shell(group: &str) -> Self {
        Self {
            kind: ActionKind::Shell,
            group: group.to_owned(),
            dispatcher: String::new(),
            arg: String::new(),
            app: String::new(),
            cmd: String::new(),
            name: String::new(),
            icon: String::new(),
            steps: Vec::new(),
        }
    }

    pub fn launch(group: &str, app: &str, cmd: &str) -> Self {
        Self {
            kind: ActionKind::Launch,
            group: group.to_owned(),
            dispatcher: String::new(),
            arg: String::new(),
            app: app.to_owned(),
            cmd: cmd.to_owned(),
            name: String::new(),
            icon: String::new(),
            steps: Vec::new(),
        }
    }

    pub fn command(group: &str, name: &str, cmd: &str) -> Self {
        Self {
            kind: ActionKind::Command,
            group: group.to_owned(),
            dispatcher: String::new(),
            arg: String::new(),
            app: String::new(),
            cmd: cmd.to_owned(),
            name: name.to_owned(),
            icon: String::new(),
            steps: Vec::new(),
        }
    }

    pub fn macro_(group: &str, name: &str, icon: &str, steps: &[&str]) -> Self {
        Self {
            kind: ActionKind::Macro,
            group: group.to_owned(),
            dispatcher: String::new(),
            arg: String::new(),
            app: String::new(),
            cmd: String::new(),
            name: name.to_owned(),
            icon: icon.to_owned(),
            steps: steps.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    pub fn adopted(dispatcher: &str, arg: &str) -> Self {
        Self {
            kind: ActionKind::Adopted,
            group: "adopted".to_owned(),
            dispatcher: dispatcher.to_owned(),
            arg: arg.to_owned(),
            app: String::new(),
            cmd: String::new(),
            name: String::new(),
            icon: String::new(),
            steps: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawBind {
    pub dispatcher: String,
    pub arg: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindOrigin {
    Owned,
    Adopted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bind {
    pub mods: Vec<Mod>,
    pub key: String,
    pub action: String,
    pub origin: BindOrigin,
    pub raw: Option<RawBind>,
}

pub fn bind(mods: &[Mod], key: &str, action: &str) -> Bind {
    Bind {
        mods: mods.to_vec(),
        key: key.to_owned(),
        action: action.to_owned(),
        origin: BindOrigin::Owned,
        raw: None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutRegistry {
    pub rev: u32,
    pub actions: BTreeMap<String, Action>,
    pub binds: Vec<Bind>,
}

impl Default for ShortcutRegistry {
    fn default() -> Self {
        default_registry()
    }
}

/// A bind Hyprland reports (`hyprctl binds -j` or one parsed line).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveBind {
    pub modmask: u8,
    pub key: String,
    pub dispatcher: String,
    pub arg: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriftState {
    Owned,
    Adopted,
    External,
    Conflict,
    Missing,
}

impl DriftState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Owned => "géré",
            Self::Adopted => "adopté",
            Self::External => "externe",
            Self::Conflict => "conflit",
            Self::Missing => "manquant",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriftRow {
    pub state: DriftState,
    pub chord: String,
    pub live: Option<LiveBind>,
    pub bind: Option<Bind>,
}

impl DriftRow {
    /// The Hyprland line this row shows: the live line if there is one,
    /// otherwise what the table would write. `None` for an external line.
    pub fn line(&self, reg: &ShortcutRegistry) -> Option<String> {
        if let Some(live) = &self.live {
            let mods = mods_of(live.modmask)
                .iter()
                .map(|m| m.name())
                .collect::<Vec<_>>()
                .join(" ");
            return Some(
                format!(
                    "bind = {}, {}, {}, {}",
                    mods, live.key, live.dispatcher, live.arg
                )
                .trim_end()
                .to_owned(),
            );
        }
        self.bind.as_ref().map(|b| bind_line(reg, b))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlockInfo {
    pub found: bool,
    pub rev: u32,
    pub sig: String,
    pub body: String,
    pub intact: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandEdit {
    pub change: HandChange,
    pub line: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandChange {
    Added,
    Removed,
}

/// ADR-025: what an explicit write of the signed block did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockWriteOutcome {
    pub written: bool,
    pub blocked: bool,
    pub rev: u32,
    pub backup: bool,
    pub detail: String,
}

impl BlockWriteOutcome {
    pub fn blocked(detail: &str) -> Self {
        Self {
            written: false,
            blocked: true,
            rev: 0,
            backup: false,
            detail: detail.to_owned(),
        }
    }

    pub fn failed(detail: &str) -> Self {
        Self {
            written: false,
            blocked: false,
            rev: 0,
            backup: false,
            detail: detail.to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncOutcome {
    pub conf: String,
    pub written: bool,
    pub blocked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    pub at: String,
    pub rev: u32,
    pub n: usize,
    pub bad: usize,
    pub why: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportOutcome {
    pub options: Vec<String>,
    pub adopted: usize,
    pub released: usize,
    pub ignored: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub by: &'static str,
    pub action: String,
}

/// SHA-256 as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// A command is one line of `hyprland.conf`: a newline would break the block.
pub fn one_line(cmd: &str) -> String {
    cmd.replace(['\r', '\n'], " ").trim().to_owned()
}

/// The Hyprland line for one bind.
pub fn bind_line(reg: &ShortcutRegistry, b: &Bind) -> String {
    let mods = MOD_ORDER
        .iter()
        .copied()
        .filter(|m| b.mods.contains(m))
        .map(|m| m.name())
        .collect::<Vec<_>>()
        .join(" ");
    if b.origin == BindOrigin::Adopted
        && let Some(raw) = &b.raw
    {
        return format!(
            "bind = {}, {}, {}, {}",
            mods, b.key, raw.dispatcher, raw.arg
        )
        .trim_end()
        .to_owned();
    }
    let Some(a) = reg.actions.get(&b.action) else {
        return format!("# unknown action {}", b.action);
    };
    if a.kind == ActionKind::Dispatch {
        return if a.arg.is_empty() {
            format!("bind = {}, {}, {},", mods, b.key, a.dispatcher)
        } else {
            format!("bind = {}, {}, {}, {}", mods, b.key, a.dispatcher, a.arg)
        };
    }
    let fallback = if matches!(a.kind, ActionKind::Launch | ActionKind::Command) {
        format!(" || {}", one_line(&a.cmd))
    } else {
        String::new()
    };
    format!(
        "bind = {}, {}, exec, gnosix-ctl action {}{}",
        mods, b.key, b.action, fallback
    )
}

/// What `hyprctl binds -j` reports for this bind.
pub fn live_bind(reg: &ShortcutRegistry, b: &Bind) -> LiveBind {
    parse_binds(&bind_line(reg, b))
        .into_iter()
        .next()
        .unwrap_or(LiveBind {
            modmask: modmask(&b.mods),
            key: b.key.clone(),
            dispatcher: String::new(),
            arg: String::new(),
        })
}

/// The block body: the wm's options and rules first (config lines, from the
/// wm module), then the binds.
pub fn block_body(reg: &ShortcutRegistry, config: &[String]) -> String {
    let mut lines: Vec<String> = config.to_vec();
    lines.extend(reg.binds.iter().map(|b| bind_line(reg, b)));
    lines.join("\n")
}

pub fn signed_block(reg: &ShortcutRegistry, config: &[String]) -> String {
    let body = block_body(reg, config);
    format!(
        "# gnosix:begin rev={} sha256={}\n{}\n# gnosix:end",
        reg.rev,
        sha256_hex(body.as_bytes()),
        body
    )
}

/// Byte span of the any-block in `conf` (from the begin line's start to the
/// end of the `# gnosix:end` line, its newline excluded).
fn any_block_span(conf: &str) -> Option<(usize, usize)> {
    let mut begin: Option<usize> = None;
    let mut offset = 0usize;
    for raw in conf.split_inclusive('\n') {
        let content = raw.trim_end_matches('\n').trim_end_matches('\r');
        if begin.is_none() && content.starts_with("# gnosix:begin") {
            begin = Some(offset);
        } else if let Some(start) = begin
            && content == "# gnosix:end"
        {
            let end = offset + raw.trim_end_matches('\n').trim_end_matches('\r').len();
            return Some((start, end));
        }
        offset += raw.len();
    }
    None
}

/// The block in a config file, and whether its signature holds.
pub fn read_block(conf: &str) -> BlockInfo {
    let Some((start, end)) = any_block_span(conf) else {
        return BlockInfo::default();
    };
    let block = &conf[start..end];
    let mut lines = block.lines();
    let Some(head) = lines.next() else {
        return BlockInfo::default();
    };
    let rest = head.strip_prefix("# gnosix:begin rev=").unwrap_or("");
    let Some((rev, sig_part)) = rest.split_once(" sha256=") else {
        return BlockInfo::default();
    };
    let Ok(rev) = rev.parse::<u32>() else {
        return BlockInfo::default();
    };
    if sig_part.len() != 64 || !sig_part.chars().all(|c| c.is_ascii_hexdigit()) {
        return BlockInfo::default();
    }
    let body_lines: Vec<&str> = lines.collect();
    if body_lines.last() != Some(&"# gnosix:end") {
        return BlockInfo::default();
    }
    let body = body_lines[..body_lines.len() - 1].join("\n");
    BlockInfo {
        found: true,
        rev,
        sig: sig_part.to_owned(),
        intact: sha256_hex(body.as_bytes()) == sig_part,
        body,
    }
}

/// The block body's lines changed by hand: what is there now against what
/// Gnosix would write.
pub fn hand_edits(reg: &ShortcutRegistry, conf: &str, config: &[String]) -> Vec<HandEdit> {
    let blk = read_block(conf);
    if !blk.found || blk.intact {
        return Vec::new();
    }
    let body = block_body(reg, config);
    let want: BTreeSet<&str> = body.split('\n').collect();
    let have: BTreeSet<&str> = blk.body.split('\n').collect();
    let mut out: Vec<HandEdit> = have
        .iter()
        .filter(|l| !want.contains(*l))
        .map(|line| HandEdit {
            change: HandChange::Added,
            line: (*line).to_owned(),
        })
        .collect();
    out.extend(
        want.iter()
            .filter(|l| !have.contains(*l))
            .map(|line| HandEdit {
                change: HandChange::Removed,
                line: (*line).to_owned(),
            }),
    );
    out
}

pub fn write_block(reg: &ShortcutRegistry, conf: &str, config: &[String]) -> String {
    let blk = signed_block(reg, config);
    if let Some((start, end)) = any_block_span(conf) {
        return format!("{}{}{}", &conf[..start], blk, &conf[end..]);
    }
    format!("{}\n\n{}\n", conf.trim_end(), blk)
}

/// Write the block again if it changed; never over a hand edit. The rev
/// moves only when the body does.
pub fn sync_block(reg: &mut ShortcutRegistry, conf: &str, config: &[String]) -> SyncOutcome {
    let blk = read_block(conf);
    if blk.found && !blk.intact {
        return SyncOutcome {
            conf: conf.to_owned(),
            written: false,
            blocked: true,
        };
    }
    if blk.found && blk.body == block_body(reg, config) {
        return SyncOutcome {
            conf: conf.to_owned(),
            written: false,
            blocked: false,
        };
    }
    if blk.found {
        reg.rev = reg.rev.max(blk.rev) + 1;
    }
    SyncOutcome {
        conf: write_block(reg, conf, config),
        written: true,
        blocked: false,
    }
}

/// What a write of the block left, read back from the file.
pub fn receipt_of(reg: &ShortcutRegistry, conf: &str, why: &str, at: &str) -> Receipt {
    let rows = classify(reg, &parse_binds(conf));
    Receipt {
        at: at.to_owned(),
        rev: read_block(conf).rev,
        n: reg.binds.len(),
        bad: rows
            .iter()
            .filter(|r| matches!(r.state, DriftState::Conflict | DriftState::Missing))
            .count(),
        why: why.to_owned(),
    }
}

pub fn add_receipt(list: &[Receipt], r: Receipt) -> Vec<Receipt> {
    let mut out = Vec::with_capacity(list.len() + 1);
    out.push(r);
    out.extend(list.iter().cloned());
    out.truncate(RECEIPTS_KEPT);
    out
}

/// The binds a whole config declares (what Hyprland would load), in order.
pub fn parse_binds(conf: &str) -> Vec<LiveBind> {
    let mut out = Vec::new();
    for raw in conf.lines() {
        let line = raw.trim_start();
        let Some(eq) = line.find('=') else {
            continue;
        };
        let head = line[..eq].trim();
        let Some(suffix) = head.strip_prefix("bind") else {
            continue;
        };
        if !suffix.chars().all(|c| c.is_ascii_lowercase()) {
            continue;
        }
        let rest = &line[eq + 1..];
        let parts: Vec<&str> = rest.splitn(4, ',').collect();
        if parts.len() < 3 {
            continue;
        }
        let mods = parts[0].trim().to_uppercase();
        let mask = mods
            .split(|c: char| c.is_whitespace() || c == '_')
            .filter(|s| !s.is_empty())
            .fold(0u8, |m, tok| m | mod_bit(tok));
        out.push(LiveBind {
            modmask: mask,
            key: parts[1].trim().to_owned(),
            dispatcher: parts[2].trim().to_owned(),
            arg: parts.get(3).map(|s| s.trim()).unwrap_or("").to_owned(),
        });
    }
    out
}

/// The live binds against the registry.
pub fn classify(reg: &ShortcutRegistry, live: &[LiveBind]) -> Vec<DriftRow> {
    let want: Vec<(String, &Bind)> = reg
        .binds
        .iter()
        .map(|b| (chord_key(&b.mods, &b.key), b))
        .collect();
    let mut rows = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let window_card_bind = parse_binds(WINDOW_CARD_BIND).into_iter().next();
    for l in live {
        if window_card_bind.as_ref().is_some_and(|infra| {
            infra.modmask == l.modmask
                && infra.key == l.key
                && infra.dispatcher == l.dispatcher
                && infra.arg == l.arg
        }) {
            continue;
        }
        let k = format!("{}:{}", l.modmask, l.key.to_lowercase());
        let Some((_, b)) = want.iter().find(|(ck, _)| *ck == k) else {
            rows.push(DriftRow {
                state: DriftState::External,
                chord: k,
                live: Some(l.clone()),
                bind: None,
            });
            continue;
        };
        seen.insert(k.clone());
        let exp = live_bind(reg, b);
        let same = exp.dispatcher == l.dispatcher && exp.arg == l.arg;
        rows.push(DriftRow {
            state: if same {
                if b.origin == BindOrigin::Adopted {
                    DriftState::Adopted
                } else {
                    DriftState::Owned
                }
            } else {
                DriftState::Conflict
            },
            chord: k,
            live: Some(l.clone()),
            bind: Some((*b).clone()),
        });
    }
    for (k, b) in want {
        if !seen.contains(&k) {
            rows.push(DriftRow {
                state: DriftState::Missing,
                chord: k,
                live: None,
                bind: Some(b.clone()),
            });
        }
    }
    rows
}

/// Adopt: the user's line becomes a bind of the table (Gnosix writes it, as
/// it is).
pub fn adopt(reg: &mut ShortcutRegistry, row: &DriftRow) -> Option<String> {
    let live = row.live.as_ref()?;
    let mods = mods_of(live.modmask);
    let id = format!(
        "adopted.{}-{}",
        mods.iter()
            .map(|m| m.name().to_lowercase())
            .collect::<Vec<_>>()
            .join("-"),
        live.key.to_lowercase()
    );
    reg.actions
        .insert(id.clone(), Action::adopted(&live.dispatcher, &live.arg));
    reg.binds
        .retain(|b| chord_key(&b.mods, &b.key) != row.chord);
    reg.binds.push(Bind {
        mods,
        key: live.key.clone(),
        action: id.clone(),
        origin: BindOrigin::Adopted,
        raw: Some(RawBind {
            dispatcher: live.dispatcher.clone(),
            arg: live.arg.clone(),
        }),
    });
    Some(id)
}

/// Release: Gnosix drops its own bind on that chord and leaves it to the
/// user's file.
pub fn release(reg: &mut ShortcutRegistry, row: &DriftRow) {
    reg.binds
        .retain(|b| chord_key(&b.mods, &b.key) != row.chord);
    let used: BTreeSet<String> = reg.binds.iter().map(|b| b.action.clone()).collect();
    reg.actions
        .retain(|id, a| !(a.kind == ActionKind::Adopted && !used.contains(id)));
}

/// The rows the operator is asked about: a line of their file on a chord the
/// table does not hold, a line that differs from the table's, a bind not
/// loaded.
pub fn drift_rows(reg: &ShortcutRegistry, conf: &str) -> Vec<DriftRow> {
    classify(reg, &parse_binds(conf))
        .into_iter()
        .filter(|r| {
            matches!(
                r.state,
                DriftState::External | DriftState::Conflict | DriftState::Missing
            )
        })
        .collect()
}

/// Import a hand edit of the block: a bind line added by hand is adopted, a
/// bind line removed by hand is released (unless the same chord was
/// re-added), an option line added by hand is returned for the wm to take;
/// any other line is counted as not taken.
pub fn import_edits(reg: &mut ShortcutRegistry, conf: &str, config: &[String]) -> ImportOutcome {
    let edits = hand_edits(reg, conf, config);
    let chord_of_line = |line: &str| -> Option<(String, LiveBind)> {
        parse_binds(line).into_iter().next().map(|p| {
            let chord = format!("{}:{}", p.modmask, p.key.to_lowercase());
            (chord, p)
        })
    };
    let added: BTreeSet<String> = edits
        .iter()
        .filter(|e| e.change == HandChange::Added)
        .filter_map(|e| chord_of_line(&e.line).map(|(c, _)| c))
        .collect();
    let mut out = ImportOutcome::default();
    for e in &edits {
        if let Some((chord, live)) = chord_of_line(&e.line) {
            if e.change == HandChange::Added {
                let row = DriftRow {
                    state: DriftState::External,
                    chord: chord.clone(),
                    live: Some(live),
                    bind: None,
                };
                adopt(reg, &row);
                out.adopted += 1;
            } else if !added.contains(&chord) {
                let row = DriftRow {
                    state: DriftState::Missing,
                    chord,
                    live: None,
                    bind: None,
                };
                release(reg, &row);
                out.released += 1;
            }
            continue;
        }
        if e.change == HandChange::Added && is_option_line(&e.line) {
            out.options.push(e.line.clone());
        } else if e.change == HandChange::Added {
            out.ignored += 1;
        }
    }
    out
}

/// An option line of the wm's config block (`name:field = value`).
fn is_option_line(line: &str) -> bool {
    let Some((head, _)) = line.split_once(" = ") else {
        return false;
    };
    let Some((a, b)) = head.split_once(':') else {
        return false;
    };
    !a.is_empty()
        && !b.is_empty()
        && a.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        && b.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}

/// The chords already taken (to answer while a new shortcut is recorded).
pub fn conflicts_for(
    reg: &ShortcutRegistry,
    live: &[LiveBind],
    mods: &[Mod],
    key: &str,
    except: Option<usize>,
) -> Vec<Conflict> {
    let k = chord_key(mods, key);
    let mut out: Vec<Conflict> = reg
        .binds
        .iter()
        .enumerate()
        .filter(|(i, b)| Some(*i) != except && chord_key(&b.mods, &b.key) == k)
        .map(|(_, b)| Conflict {
            by: "gnosix",
            action: b.action.clone(),
        })
        .collect();
    let ours: BTreeSet<String> = reg
        .binds
        .iter()
        .map(|b| {
            let l = live_bind(reg, b);
            format!(
                "{}:{}:{}:{}",
                l.modmask,
                l.key.to_lowercase(),
                l.dispatcher,
                l.arg
            )
        })
        .collect();
    for l in live {
        let lk = format!("{}:{}", l.modmask, l.key.to_lowercase());
        let full = format!(
            "{}:{}:{}:{}",
            l.modmask,
            l.key.to_lowercase(),
            l.dispatcher,
            l.arg
        );
        if lk == k && !ours.contains(&full) {
            out.push(Conflict {
                by: "hyprland",
                action: format!("{} {}", l.dispatcher, l.arg).trim().to_owned(),
            });
        }
    }
    out
}

/// The registry as data: checked whole before it is used (a stored one that
/// does not check is dropped). Two binds on one chord are refused: the second
/// would be a silent override.
pub fn registry_errors(reg: &ShortcutRegistry) -> Vec<String> {
    let mut e = Vec::new();
    if reg.rev < 1 {
        e.push(format!("rev {}", reg.rev));
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for b in &reg.binds {
        if b.key.is_empty() {
            e.push("a bind is malformed: empty key".to_owned());
            continue;
        }
        if !reg.actions.contains_key(&b.action) {
            e.push(format!("{}: unknown action", b.action));
        }
        if b.origin == BindOrigin::Adopted && b.raw.is_none() {
            e.push(format!("{}: adopted without its line", b.action));
        }
        let k = chord_key(&b.mods, &b.key);
        if seen.contains(&k) {
            e.push(format!("{}: two binds", chord_label(&b.mods, &b.key)));
        }
        seen.insert(k);
    }
    for (id, a) in &reg.actions {
        if a.kind != ActionKind::Macro {
            continue;
        }
        if a.name.is_empty() {
            e.push(format!("{id}: a malformed macro"));
            continue;
        }
        for st in &a.steps {
            match reg.actions.get(st) {
                None => e.push(format!("{id}: unknown step {st}")),
                Some(step) if step.kind == ActionKind::Macro => {
                    e.push(format!("{id}: a macro in a macro ({st})"))
                }
                _ => {}
            }
        }
    }
    e
}

/// The chord of a key code as a keyboard event names it (`KeyboardEvent.code`
/// → Hyprland key); `None` for a modifier or a key the table does not bind.
pub fn key_name_from_code(code: &str) -> Option<String> {
    if let Some(rest) = code.strip_prefix("Key")
        && rest.len() == 1
        && rest.chars().all(|c| c.is_ascii_uppercase())
    {
        return Some(rest.to_owned());
    }
    if let Some(rest) = code.strip_prefix("Digit")
        && rest.len() == 1
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return Some(rest.to_owned());
    }
    if let Some(rest) = code.strip_prefix('F')
        && !rest.is_empty()
        && let Ok(n) = rest.parse::<u8>()
        && (1..=12).contains(&n)
        && rest == n.to_string()
    {
        return Some(code.to_owned());
    }
    let named = match code {
        "Space" => "Space",
        "Escape" => "Escape",
        "Enter" => "Return",
        "Backspace" => "BackSpace",
        "Tab" => "Tab",
        "Backquote" => "grave",
        "Comma" => "comma",
        "Period" => "period",
        "Equal" => "equal",
        "Minus" => "minus",
        "Slash" => "slash",
        "Semicolon" => "semicolon",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "PageUp" => "Page_Up",
        "PageDown" => "Page_Down",
        "Home" => "Home",
        "End" => "End",
        "Delete" => "Delete",
        "Insert" => "Insert",
        _ => return None,
    };
    Some(named.to_owned())
}

const LABELS: [(&str, &str); 40] = [
    ("appstack.toggle", "Ouvrir l’AppStack"),
    ("settings.open", "Ouvrir les Réglages"),
    ("session.open", "Menu de session"),
    ("notifications.toggle", "Notifications"),
    ("notifications.dnd", "Ne pas déranger"),
    ("dictation.toggle", "Dictée"),
    ("deck.focus", "Aller au Deck"),
    ("bar.focus", "Aller à la Bar"),
    ("wm.overview", "Vue d’ensemble"),
    ("wm.switcher", "Sélecteur de fenêtres"),
    ("capture.open", "Capture et partage d’écran"),
    ("wm.killactive", "Fermer la fenêtre"),
    ("wm.fullscreen", "Plein écran"),
    ("wm.maximize", "Agrandir"),
    ("wm.togglefloating", "Flottante ou en mosaïque"),
    ("wm.togglesplit", "Changer le sens du partage"),
    ("wm.swapsplit", "Échanger les deux côtés"),
    ("wm.pseudo", "Pseudo-mosaïque"),
    ("wm.pin", "Épingler la fenêtre"),
    ("wm.center", "Centrer la fenêtre"),
    ("wm.cyclenext", "Fenêtre suivante"),
    ("wm.cycleprev", "Fenêtre précédente"),
    ("wm.focuslast", "Dernière fenêtre"),
    ("wm.ws.next", "Espace suivant"),
    ("wm.ws.prev", "Espace précédent"),
    ("wm.ws.previous", "Espace d’avant"),
    ("wm.special", "Espace spécial"),
    ("wm.movetospecial", "Envoyer à l’espace spécial"),
    ("wm.group.toggle", "Grouper ou défaire"),
    ("wm.group.next", "Onglet suivant"),
    ("wm.group.prev", "Onglet précédent"),
    ("wm.group.out", "Sortir du groupe"),
    ("wm.master.swap", "Échanger avec la maîtresse"),
    ("wm.master.add", "Une maîtresse de plus"),
    ("wm.master.remove", "Une maîtresse de moins"),
    ("wm.master.orientation", "Tourner la maîtresse"),
    ("wm.stash", "Ranger dans la cache"),
    ("deck.drawLast", "Ouvrir la cache sur la dernière rangée"),
    ("cmd.screenshot", "Capture de zone"),
    ("cmd.colorpick", "Pipette"),
];

pub fn app_name(app: &str) -> &str {
    match app {
        "terminal" => "Terminal",
        "files" => "Fichiers",
        "browser" => "Navigateur",
        other => other,
    }
}

/// The French label of one action, as the mockup's `actionLabel`.
pub fn action_label(reg: &ShortcutRegistry, id: &str) -> String {
    let Some(a) = reg.actions.get(id) else {
        return id.to_owned();
    };
    if a.kind == ActionKind::Adopted {
        return format!("{} {}", a.dispatcher, a.arg).trim().to_owned();
    }
    if matches!(a.kind, ActionKind::Command | ActionKind::Macro) && !a.name.is_empty() {
        return if a.kind == ActionKind::Macro {
            format!("★ {}", a.name)
        } else {
            a.name.clone()
        };
    }
    if let Some((_, label)) = LABELS.iter().find(|(k, _)| *k == id) {
        return (*label).to_owned();
    }
    if let Some(n) = id.strip_prefix("wm.ws.")
        && !n.is_empty()
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return format!("Aller à l’espace {n}");
    }
    if let Some(n) = id.strip_prefix("wm.movetows.")
        && !n.is_empty()
        && n.chars().all(|c| c.is_ascii_digit())
    {
        return format!("Envoyer à l’espace {n}");
    }
    let dir = |d: &str| match d {
        "l" => "à gauche",
        "r" => "à droite",
        "u" => "en haut",
        "d" => "en bas",
        _ => "",
    };
    let parts: Vec<&str> = id.split('.').collect();
    if parts.len() == 4 && parts[0] == "wm" && parts[1] == "group" && parts[2] == "into" {
        return format!("Entrer dans le groupe {}", dir(parts[3]));
    }
    if parts.len() == 3 && parts[0] == "wm" {
        let verb = match parts[1] {
            "focus" => Some("Focus"),
            "move" => Some("Déplacer"),
            "resize" => Some("Bord"),
            _ => None,
        };
        if let Some(verb) = verb {
            return format!("{verb} {}", dir(parts[2]));
        }
    }
    if a.kind == ActionKind::Launch {
        return format!("Lancer {}", app_name(&a.app));
    }
    id.to_owned()
}

pub fn default_registry() -> ShortcutRegistry {
    let mut actions: std::collections::BTreeMap<String, Action> = std::collections::BTreeMap::new();
    actions.insert("appstack.toggle".to_owned(), Action::shell("shell"));
    actions.insert("settings.open".to_owned(), Action::shell("shell"));
    actions.insert("session.open".to_owned(), Action::shell("shell"));
    actions.insert("notifications.toggle".to_owned(), Action::shell("shell"));
    actions.insert("notifications.dnd".to_owned(), Action::shell("shell"));
    actions.insert("dictation.toggle".to_owned(), Action::shell("shell"));
    actions.insert("deck.focus".to_owned(), Action::shell("shell"));
    actions.insert("bar.focus".to_owned(), Action::shell("shell"));
    actions.insert("wm.overview".to_owned(), Action::shell("windows"));
    actions.insert("wm.switcher".to_owned(), Action::shell("windows"));
    actions.insert("capture.open".to_owned(), Action::shell("windows"));
    actions.insert(
        "wm.killactive".to_owned(),
        Action::dispatch("windows", "killactive", ""),
    );
    actions.insert(
        "wm.fullscreen".to_owned(),
        Action::dispatch("windows", "fullscreen", "0"),
    );
    actions.insert(
        "wm.maximize".to_owned(),
        Action::dispatch("windows", "fullscreen", "1"),
    );
    actions.insert(
        "wm.togglefloating".to_owned(),
        Action::dispatch("windows", "togglefloating", ""),
    );
    actions.insert(
        "wm.togglesplit".to_owned(),
        Action::dispatch("windows", "togglesplit", ""),
    );
    actions.insert(
        "wm.swapsplit".to_owned(),
        Action::dispatch("windows", "swapsplit", ""),
    );
    actions.insert(
        "wm.pseudo".to_owned(),
        Action::dispatch("windows", "pseudo", ""),
    );
    actions.insert("wm.pin".to_owned(), Action::dispatch("windows", "pin", ""));
    actions.insert(
        "wm.center".to_owned(),
        Action::dispatch("windows", "centerwindow", ""),
    );
    actions.insert(
        "wm.resize.l".to_owned(),
        Action::dispatch("windows", "resizeactive", "-40 0"),
    );
    actions.insert(
        "wm.resize.r".to_owned(),
        Action::dispatch("windows", "resizeactive", "40 0"),
    );
    actions.insert(
        "wm.resize.u".to_owned(),
        Action::dispatch("windows", "resizeactive", "0 -40"),
    );
    actions.insert(
        "wm.resize.d".to_owned(),
        Action::dispatch("windows", "resizeactive", "0 40"),
    );
    actions.insert(
        "wm.focus.l".to_owned(),
        Action::dispatch("focus", "movefocus", "l"),
    );
    actions.insert(
        "wm.move.l".to_owned(),
        Action::dispatch("focus", "movewindow", "l"),
    );
    actions.insert(
        "wm.focus.r".to_owned(),
        Action::dispatch("focus", "movefocus", "r"),
    );
    actions.insert(
        "wm.move.r".to_owned(),
        Action::dispatch("focus", "movewindow", "r"),
    );
    actions.insert(
        "wm.focus.u".to_owned(),
        Action::dispatch("focus", "movefocus", "u"),
    );
    actions.insert(
        "wm.move.u".to_owned(),
        Action::dispatch("focus", "movewindow", "u"),
    );
    actions.insert(
        "wm.focus.d".to_owned(),
        Action::dispatch("focus", "movefocus", "d"),
    );
    actions.insert(
        "wm.move.d".to_owned(),
        Action::dispatch("focus", "movewindow", "d"),
    );
    actions.insert(
        "wm.cyclenext".to_owned(),
        Action::dispatch("focus", "cyclenext", ""),
    );
    actions.insert(
        "wm.cycleprev".to_owned(),
        Action::dispatch("focus", "cyclenext", "prev"),
    );
    actions.insert(
        "wm.focuslast".to_owned(),
        Action::dispatch("focus", "focuscurrentorlast", ""),
    );
    actions.insert(
        "wm.ws.1".to_owned(),
        Action::dispatch("workspaces", "workspace", "1"),
    );
    actions.insert(
        "wm.movetows.1".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "1"),
    );
    actions.insert(
        "wm.ws.2".to_owned(),
        Action::dispatch("workspaces", "workspace", "2"),
    );
    actions.insert(
        "wm.movetows.2".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "2"),
    );
    actions.insert(
        "wm.ws.3".to_owned(),
        Action::dispatch("workspaces", "workspace", "3"),
    );
    actions.insert(
        "wm.movetows.3".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "3"),
    );
    actions.insert(
        "wm.ws.4".to_owned(),
        Action::dispatch("workspaces", "workspace", "4"),
    );
    actions.insert(
        "wm.movetows.4".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "4"),
    );
    actions.insert(
        "wm.ws.5".to_owned(),
        Action::dispatch("workspaces", "workspace", "5"),
    );
    actions.insert(
        "wm.movetows.5".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "5"),
    );
    actions.insert(
        "wm.ws.6".to_owned(),
        Action::dispatch("workspaces", "workspace", "6"),
    );
    actions.insert(
        "wm.movetows.6".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "6"),
    );
    actions.insert(
        "wm.ws.7".to_owned(),
        Action::dispatch("workspaces", "workspace", "7"),
    );
    actions.insert(
        "wm.movetows.7".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "7"),
    );
    actions.insert(
        "wm.ws.8".to_owned(),
        Action::dispatch("workspaces", "workspace", "8"),
    );
    actions.insert(
        "wm.movetows.8".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "8"),
    );
    actions.insert(
        "wm.ws.9".to_owned(),
        Action::dispatch("workspaces", "workspace", "9"),
    );
    actions.insert(
        "wm.movetows.9".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "9"),
    );
    actions.insert(
        "wm.ws.10".to_owned(),
        Action::dispatch("workspaces", "workspace", "10"),
    );
    actions.insert(
        "wm.movetows.10".to_owned(),
        Action::dispatch("workspaces", "movetoworkspace", "10"),
    );
    actions.insert(
        "wm.ws.next".to_owned(),
        Action::dispatch("workspaces", "workspace", "e+1"),
    );
    actions.insert(
        "wm.ws.prev".to_owned(),
        Action::dispatch("workspaces", "workspace", "e-1"),
    );
    actions.insert(
        "wm.ws.previous".to_owned(),
        Action::dispatch("workspaces", "workspace", "previous"),
    );
    actions.insert(
        "wm.special".to_owned(),
        Action::dispatch("workspaces", "togglespecialworkspace", ""),
    );
    actions.insert(
        "wm.movetospecial".to_owned(),
        Action::dispatch("workspaces", "movetoworkspacesilent", "special"),
    );
    actions.insert(
        "wm.group.toggle".to_owned(),
        Action::dispatch("groups", "togglegroup", ""),
    );
    actions.insert(
        "wm.group.next".to_owned(),
        Action::dispatch("groups", "changegroupactive", "f"),
    );
    actions.insert(
        "wm.group.prev".to_owned(),
        Action::dispatch("groups", "changegroupactive", "b"),
    );
    actions.insert(
        "wm.group.out".to_owned(),
        Action::dispatch("groups", "moveoutofgroup", ""),
    );
    actions.insert(
        "wm.group.into.l".to_owned(),
        Action::dispatch("groups", "moveintogroup", "l"),
    );
    actions.insert(
        "wm.group.into.r".to_owned(),
        Action::dispatch("groups", "moveintogroup", "r"),
    );
    actions.insert(
        "wm.group.into.u".to_owned(),
        Action::dispatch("groups", "moveintogroup", "u"),
    );
    actions.insert(
        "wm.group.into.d".to_owned(),
        Action::dispatch("groups", "moveintogroup", "d"),
    );
    actions.insert(
        "wm.master.swap".to_owned(),
        Action::dispatch("layout", "layoutmsg", "swapwithmaster"),
    );
    actions.insert(
        "wm.master.add".to_owned(),
        Action::dispatch("layout", "layoutmsg", "addmaster"),
    );
    actions.insert(
        "wm.master.remove".to_owned(),
        Action::dispatch("layout", "layoutmsg", "removemaster"),
    );
    actions.insert(
        "wm.master.orientation".to_owned(),
        Action::dispatch("layout", "layoutmsg", "orientationnext"),
    );
    actions.insert(
        "wm.stash".to_owned(),
        Action::dispatch("deck", "movetoworkspacesilent", "special:stash"),
    );
    actions.insert("deck.drawLast".to_owned(), Action::shell("deck"));
    actions.insert(
        "launch.terminal".to_owned(),
        Action::launch("apps", "terminal", "kitty"),
    );
    actions.insert(
        "launch.files".to_owned(),
        Action::launch("apps", "files", "skwir"),
    );
    actions.insert(
        "launch.browser".to_owned(),
        Action::launch("apps", "browser", "firefox"),
    );
    actions.insert(
        "cmd.screenshot".to_owned(),
        Action::command(
            "commands",
            "Capture de zone",
            "grim -g \"$(slurp)\" ~/Images/capture.png",
        ),
    );
    actions.insert(
        "cmd.colorpick".to_owned(),
        Action::command("commands", "Pipette", "hyprpicker -a"),
    );
    actions.insert(
        "macro.focus-mode".to_owned(),
        Action::macro_(
            "macros",
            "Mode focus",
            "target",
            &[
                "wm.ws.3",
                "launch.terminal",
                "launch.browser",
                "notifications.dnd",
            ],
        ),
    );
    actions.insert(
        "macro.morning".to_owned(),
        Action::macro_(
            "macros",
            "Matin",
            "sun",
            &["wm.ws.1", "launch.browser", "launch.files"],
        ),
    );
    let binds = vec![
        bind(&[Mod::Super], "Space", "appstack.toggle"),
        bind(&[Mod::Super], "comma", "settings.open"),
        bind(&[Mod::Super], "Escape", "session.open"),
        bind(&[Mod::Super], "N", "notifications.toggle"),
        bind(&[Mod::Super, Mod::Shift], "N", "notifications.dnd"),
        bind(&[Mod::Super], "D", "dictation.toggle"),
        bind(&[Mod::Super], "K", "deck.focus"),
        bind(&[Mod::Super, Mod::Shift], "B", "bar.focus"),
        bind(&[Mod::Super], "A", "wm.overview"),
        bind(&[Mod::Super], "W", "wm.switcher"),
        bind(&[Mod::Super], "Q", "wm.killactive"),
        bind(&[Mod::Super], "F", "wm.fullscreen"),
        bind(&[Mod::Super], "M", "wm.maximize"),
        bind(&[Mod::Super], "V", "wm.togglefloating"),
        bind(&[Mod::Super], "J", "wm.togglesplit"),
        bind(&[Mod::Super, Mod::Shift], "J", "wm.swapsplit"),
        bind(&[Mod::Super, Mod::Ctrl], "P", "wm.pseudo"),
        bind(&[Mod::Super], "Y", "wm.pin"),
        bind(&[Mod::Super, Mod::Ctrl], "C", "wm.center"),
        bind(&[Mod::Super, Mod::Ctrl], "Left", "wm.resize.l"),
        bind(&[Mod::Super, Mod::Ctrl], "Right", "wm.resize.r"),
        bind(&[Mod::Super, Mod::Ctrl], "Up", "wm.resize.u"),
        bind(&[Mod::Super, Mod::Ctrl], "Down", "wm.resize.d"),
        bind(&[Mod::Super], "Left", "wm.focus.l"),
        bind(&[Mod::Super], "Right", "wm.focus.r"),
        bind(&[Mod::Super], "Up", "wm.focus.u"),
        bind(&[Mod::Super], "Down", "wm.focus.d"),
        bind(&[Mod::Super, Mod::Shift], "Left", "wm.move.l"),
        bind(&[Mod::Super, Mod::Shift], "Right", "wm.move.r"),
        bind(&[Mod::Super, Mod::Shift], "Up", "wm.move.u"),
        bind(&[Mod::Super, Mod::Shift], "Down", "wm.move.d"),
        bind(&[Mod::Super], "period", "wm.cyclenext"),
        bind(&[Mod::Super, Mod::Shift], "period", "wm.cycleprev"),
        bind(&[Mod::Super, Mod::Shift], "BackSpace", "wm.focuslast"),
        bind(&[Mod::Super], "1", "wm.ws.1"),
        bind(&[Mod::Super], "2", "wm.ws.2"),
        bind(&[Mod::Super], "3", "wm.ws.3"),
        bind(&[Mod::Super], "4", "wm.ws.4"),
        bind(&[Mod::Super], "5", "wm.ws.5"),
        bind(&[Mod::Super], "6", "wm.ws.6"),
        bind(&[Mod::Super], "7", "wm.ws.7"),
        bind(&[Mod::Super], "8", "wm.ws.8"),
        bind(&[Mod::Super], "9", "wm.ws.9"),
        bind(&[Mod::Super], "0", "wm.ws.10"),
        bind(&[Mod::Super, Mod::Shift], "1", "wm.movetows.1"),
        bind(&[Mod::Super, Mod::Shift], "2", "wm.movetows.2"),
        bind(&[Mod::Super, Mod::Shift], "3", "wm.movetows.3"),
        bind(&[Mod::Super, Mod::Shift], "4", "wm.movetows.4"),
        bind(&[Mod::Super, Mod::Shift], "5", "wm.movetows.5"),
        bind(&[Mod::Super, Mod::Shift], "6", "wm.movetows.6"),
        bind(&[Mod::Super, Mod::Shift], "7", "wm.movetows.7"),
        bind(&[Mod::Super, Mod::Shift], "8", "wm.movetows.8"),
        bind(&[Mod::Super, Mod::Shift], "9", "wm.movetows.9"),
        bind(&[Mod::Super, Mod::Shift], "0", "wm.movetows.10"),
        bind(&[Mod::Super], "Page_Down", "wm.ws.next"),
        bind(&[Mod::Super], "Page_Up", "wm.ws.prev"),
        bind(&[Mod::Super], "BackSpace", "wm.ws.previous"),
        bind(&[Mod::Super], "S", "wm.special"),
        bind(&[Mod::Super, Mod::Shift], "S", "wm.movetospecial"),
        bind(&[Mod::Super], "G", "wm.group.toggle"),
        bind(&[Mod::Super], "grave", "wm.group.next"),
        bind(&[Mod::Super, Mod::Shift], "grave", "wm.group.prev"),
        bind(&[Mod::Super, Mod::Shift], "G", "wm.group.out"),
        bind(
            &[Mod::Super, Mod::Ctrl, Mod::Shift],
            "Left",
            "wm.group.into.l",
        ),
        bind(
            &[Mod::Super, Mod::Ctrl, Mod::Shift],
            "Right",
            "wm.group.into.r",
        ),
        bind(
            &[Mod::Super, Mod::Ctrl, Mod::Shift],
            "Up",
            "wm.group.into.u",
        ),
        bind(
            &[Mod::Super, Mod::Ctrl, Mod::Shift],
            "Down",
            "wm.group.into.d",
        ),
        bind(&[Mod::Super, Mod::Shift], "Return", "wm.master.swap"),
        bind(&[Mod::Super], "equal", "wm.master.add"),
        bind(&[Mod::Super], "minus", "wm.master.remove"),
        bind(&[Mod::Super], "O", "wm.master.orientation"),
        bind(&[Mod::Super], "Tab", "wm.stash"),
        bind(&[Mod::Super, Mod::Shift], "Tab", "deck.drawLast"),
        bind(&[Mod::Super], "Return", "launch.terminal"),
        bind(&[Mod::Super], "E", "launch.files"),
        bind(&[Mod::Super], "B", "launch.browser"),
        bind(&[Mod::Super, Mod::Shift], "P", "capture.open"),
        bind(&[Mod::Super, Mod::Shift], "C", "cmd.colorpick"),
        bind(&[Mod::Super], "F1", "macro.focus-mode"),
    ];
    ShortcutRegistry {
        rev: 1,
        actions,
        binds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Vec<String> {
        vec![
            "general:gaps_in = 4".to_owned(),
            "decoration:rounding = 12".to_owned(),
        ]
    }

    #[test]
    fn the_default_registry_is_the_mockups_table_and_checks_clean() {
        let reg = default_registry();
        assert_eq!(reg.rev, 1);
        assert_eq!(reg.actions.len(), 81);
        assert_eq!(reg.binds.len(), 79);
        assert!(
            registry_errors(&reg).is_empty(),
            "{:?}",
            registry_errors(&reg)
        );
        let kinds = |k: ActionKind| reg.actions.values().filter(|a| a.kind == k).count();
        assert_eq!(kinds(ActionKind::Shell), 12);
        assert_eq!(kinds(ActionKind::Dispatch), 62);
        assert_eq!(kinds(ActionKind::Launch), 3);
        assert_eq!(kinds(ActionKind::Command), 2);
        assert_eq!(kinds(ActionKind::Macro), 2);
        // Workspace 1 sits on Super+1, workspace 10 on Super+0.
        assert!(bind_for(&reg, &[Mod::Super], "1").is_some_and(|b| b.action == "wm.ws.1"));
        assert!(bind_for(&reg, &[Mod::Super], "0").is_some_and(|b| b.action == "wm.ws.10"));
        assert_eq!(
            chord_label(&[Mod::Super, Mod::Shift], "S"),
            "Super + Shift + S"
        );
        assert_eq!(key_name_from_code("KeyA").as_deref(), Some("A"));
        assert_eq!(key_name_from_code("Digit0").as_deref(), Some("0"));
        assert_eq!(key_name_from_code("F12").as_deref(), Some("F12"));
        assert_eq!(key_name_from_code("F13"), None);
        assert_eq!(key_name_from_code("ShiftLeft"), None);
        assert_eq!(key_name_from_code("Backquote").as_deref(), Some("grave"));
        assert_eq!(action_label(&reg, "wm.ws.3"), "Aller à l’espace 3");
        assert_eq!(
            action_label(&reg, "wm.group.into.l"),
            "Entrer dans le groupe à gauche"
        );
        assert_eq!(action_label(&reg, "launch.terminal"), "Lancer Terminal");
        assert_eq!(action_label(&reg, "macro.morning"), "★ Matin");
    }

    #[test]
    fn the_registry_refuses_a_double_chord_an_unknown_action_and_a_nested_macro() {
        let mut reg = default_registry();
        // Same chord twice: the second would be a silent override.
        let mut dup = reg.binds[1].clone();
        dup.action = "settings.open".to_owned();
        dup.key = "Space".to_owned();
        dup.mods = vec![Mod::Super];
        reg.binds.push(dup);
        assert!(
            registry_errors(&reg)
                .iter()
                .any(|e| e.contains("two binds"))
        );

        let mut reg = default_registry();
        let mut b = reg.binds[0].clone();
        b.action = "nope".to_owned();
        b.key = "Z".to_owned();
        reg.binds.push(b);
        assert!(
            registry_errors(&reg)
                .iter()
                .any(|e| e.contains("unknown action"))
        );

        let mut reg = default_registry();
        reg.actions
            .get_mut("macro.morning")
            .unwrap()
            .steps
            .push("macro.focus-mode".to_owned());
        assert!(
            registry_errors(&reg)
                .iter()
                .any(|e| e.contains("macro in a macro"))
        );

        let mut reg = default_registry();
        reg.actions
            .get_mut("macro.morning")
            .unwrap()
            .steps
            .push("ghost.action".to_owned());
        assert!(
            registry_errors(&reg)
                .iter()
                .any(|e| e.contains("unknown step"))
        );
    }

    #[test]
    fn the_window_card_bind_lives_in_the_signed_block_and_never_drifts() {
        let reg = default_registry();
        let conf = write_block(&reg, "", &window_card_config());
        assert!(conf.contains(WINDOW_CARD_BIND));
        let live = parse_binds(&conf);
        let infra = live
            .iter()
            .find(|b| b.key == "mouse:272" && b.modmask == 68)
            .expect("SUPER+CTRL mouse:272 bind in the block");
        assert_eq!(infra.dispatcher, "exec");
        assert!(infra.arg.contains("gnosix-window-card-helper hold"));
        // The infra bind is not an external drift row, and adds no SUR-012
        // shortcut control to the table.
        let rows = classify(&reg, &live);
        assert!(rows.iter().all(|r| r.chord != "68:mouse:272"));
        assert_eq!(reg.binds.len(), 79);
        assert_eq!(reg.actions.len(), 81);
    }

    #[test]
    fn a_bind_line_names_its_action_and_a_launch_keeps_its_fallback() {
        let reg = default_registry();
        let find = |id: &str| reg.binds.iter().find(|b| b.action == id).unwrap();
        assert_eq!(
            bind_line(&reg, find("settings.open")),
            "bind = SUPER, comma, exec, gnosix-ctl action settings.open"
        );
        assert_eq!(
            bind_line(&reg, find("wm.killactive")),
            "bind = SUPER, Q, killactive,"
        );
        assert_eq!(
            bind_line(&reg, find("cmd.colorpick")),
            "bind = SUPER SHIFT, C, exec, gnosix-ctl action cmd.colorpick || hyprpicker -a"
        );
        assert_eq!(one_line("a\nb\r\nc  "), "a b  c");
        assert_eq!(
            bind_line(&reg, find("launch.terminal")),
            "bind = SUPER, Return, exec, gnosix-ctl action launch.terminal || kitty"
        );
        assert_eq!(
            bind_line(&reg, find("macro.focus-mode")),
            "bind = SUPER, F1, exec, gnosix-ctl action macro.focus-mode"
        );
        let live = live_bind(&reg, find("wm.maximize"));
        assert_eq!(live.modmask, 64);
        assert_eq!(live.dispatcher, "fullscreen");
        assert_eq!(live.arg, "1");
    }

    #[test]
    fn a_signed_block_round_trips_and_a_hand_edit_breaks_its_signature() {
        let mut reg = default_registry();
        // Exact parity with the mockup's `signedBlock(defaultRegistry(), config)`.
        assert_eq!(
            sha256_hex(block_body(&reg, &config()).as_bytes()),
            "e8c56087f96c556cc5291cc8f30bb156767e8ef15c27ff2a1d33456187e8d367"
        );
        assert_eq!(
            signed_block(&reg, &config()).lines().next().unwrap(),
            "# gnosix:begin rev=1 sha256=e8c56087f96c556cc5291cc8f30bb156767e8ef15c27ff2a1d33456187e8d367"
        );
        let base = "# user line\nsource = ~/.config/hypr/gnosix.conf\n";
        let out = write_block(&reg, base, &config());
        let blk = read_block(&out);
        assert!(blk.found && blk.intact);
        assert_eq!(blk.rev, 1);
        assert_eq!(blk.sig, sha256_hex(blk.body.as_bytes()));
        assert!(out.starts_with(base));
        assert!(out.contains("general:gaps_in = 4"));
        assert!(out.contains("bind = SUPER, Space, exec, gnosix-ctl action appstack.toggle"));
        // Re-syncing an unchanged body writes nothing and keeps rev 1.
        let outcome = sync_block(&mut reg, &out, &config());
        assert!(!outcome.written && !outcome.blocked);
        assert_eq!(reg.rev, 1);
        // Changing the body rewrites the block and moves the revision.
        reg.binds.retain(|b| b.action != "macro.focus-mode");
        let outcome = sync_block(&mut reg, &out, &config());
        assert!(outcome.written && !outcome.blocked);
        assert_eq!(reg.rev, 2);
        let blk = read_block(&outcome.conf);
        assert!(blk.intact && blk.rev == 2);

        // A hand edit inside the block breaks the signature.
        let edited = outcome.conf.replace(
            "bind = SUPER, Return, exec, gnosix-ctl action launch.terminal || kitty",
            "bind = SUPER, Return, exec, foot",
        );
        let blk = read_block(&edited);
        assert!(blk.found && !blk.intact);
        let edits = hand_edits(&reg, &edited, &config());
        assert_eq!(edits.len(), 2);
        assert!(
            edits
                .iter()
                .any(|e| e.change == HandChange::Added && e.line.contains("foot"))
        );
        assert!(
            edits
                .iter()
                .any(|e| e.change == HandChange::Removed && e.line.contains("kitty"))
        );
        // Sync refuses to write over the edit.
        let before = reg.clone();
        let outcome = sync_block(&mut reg, &edited, &config());
        assert!(!outcome.written && outcome.blocked);
        assert_eq!(reg, before);
    }

    #[test]
    fn classify_reads_owned_adopted_external_conflict_and_missing() {
        let mut reg = default_registry();
        let conf = write_block(&reg, "", &config());
        let rows = classify(&reg, &parse_binds(&conf));
        assert!(rows.iter().all(|r| r.state == DriftState::Owned));
        assert_eq!(rows.len(), 79);

        // An extra line from the user's own file is external.
        let mut live = parse_binds(&conf);
        live.push(parse_binds("bind = SUPER, P, exec, wlogout").remove(0));
        // One bind differs from the table: conflict.
        live.push(LiveBind {
            modmask: 64,
            key: "Q".to_owned(),
            dispatcher: "exec".to_owned(),
            arg: "killall kitty".to_owned(),
        });
        live.retain(|l| !(l.modmask == 64 && l.key == "Q" && l.dispatcher == "killactive"));
        let rows = classify(&reg, &live);
        let count = |s: DriftState| rows.iter().filter(|r| r.state == s).count();
        assert_eq!(count(DriftState::External), 1);
        assert_eq!(count(DriftState::Conflict), 1);
        assert_eq!(count(DriftState::Missing), 0);
        // 79 binds, the Q one now conflicting: 78 owned.
        assert_eq!(count(DriftState::Owned), 78);
        let drift = drift_rows(
            &reg,
            &conf.replace(
                "bind = SUPER, Q, killactive,",
                "bind = SUPER, Q, exec, killall kitty",
            ),
        );
        assert_eq!(drift.len(), 1);
        assert_eq!(drift[0].state, DriftState::Conflict);

        // Adopting the user's line puts it in the table as an adopted bind;
        // releasing drops Gnosix's bind and the adopted action with it.
        let conflict = rows
            .iter()
            .find(|r| r.state == DriftState::Conflict)
            .unwrap();
        let id = adopt(&mut reg, conflict).unwrap();
        assert_eq!(id, "adopted.super-q");
        let adopted_row = classify(&reg, &live)
            .into_iter()
            .find(|r| r.state == DriftState::Adopted)
            .expect("the adopted bind is read back as adopted");
        assert!(adopted_row.bind.as_ref().unwrap().raw.is_some());
        assert!(
            registry_errors(&reg)
                .iter()
                .all(|e| !e.contains("adopted without"))
        );
        assert!(
            bind_line(&reg, adopted_row.bind.as_ref().unwrap()).ends_with("exec, killall kitty")
        );
        release(&mut reg, &adopted_row);
        assert!(!reg.actions.contains_key("adopted.super-q"));
        assert!(bind_for(&reg, &[Mod::Super], "Q").is_none());
    }

    #[test]
    fn importing_a_hand_edit_adopts_added_binds_and_releases_removed_ones() {
        let mut reg = default_registry();
        let conf = write_block(&reg, "", &config());
        // Add a bind and remove another by hand inside the block.
        let edited = conf
            .replace(
                "bind = SUPER, Q, killactive,\n",
                "bind = SUPER, Q, killactive,\nbind = SUPER, P, exec, wlogout\n",
            )
            .replace(
                "bind = SUPER, Return, exec, gnosix-ctl action launch.terminal || kitty\n",
                "",
            );
        assert!(!read_block(&edited).intact);
        let outcome = import_edits(&mut reg, &edited, &config());
        assert_eq!(outcome.adopted, 1);
        assert_eq!(outcome.released, 1);
        assert_eq!(outcome.ignored, 0);
        assert!(reg.actions.contains_key("adopted.super-p"));
        assert!(bind_for(&reg, &[Mod::Super], "P").is_some());
        assert!(bind_for(&reg, &[Mod::Super], "Return").is_none());
        // No added option line in this edit.
        assert!(outcome.options.is_empty());
    }

    #[test]
    fn conflicts_are_reported_for_a_chord_taken_in_the_table_or_by_hyprland() {
        let reg = default_registry();
        let live = parse_binds(
            "bind = SUPER, Space, exec, gnosix-ctl action appstack.toggle\nbind = SUPER, P, exec, wlogout",
        );
        let taken = conflicts_for(&reg, &live, &[Mod::Super], "Space", None);
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].by, "gnosix");
        assert_eq!(taken[0].action, "appstack.toggle");
        let taken = conflicts_for(&reg, &live, &[Mod::Super], "P", None);
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].by, "hyprland");
        assert_eq!(taken[0].action, "exec wlogout");
        // Excluding the bind being recorded leaves only the other side.
        let taken = conflicts_for(&reg, &live, &[Mod::Super], "Space", Some(0));
        assert!(taken.is_empty());
        assert!(conflicts_for(&reg, &live, &[Mod::Super], "F5", None).is_empty());
    }

    #[test]
    fn a_receipt_reads_the_written_block_back_and_keeps_the_last_six() {
        let mut reg = default_registry();
        let conf = write_block(&reg, "", &config());
        let r1 = receipt_of(&reg, &conf, "ajout d’un raccourci", "2026-12-30T12:00:00Z");
        assert_eq!(r1.rev, 1);
        assert_eq!(r1.n, 79);
        assert_eq!(r1.bad, 0);

        reg.binds.push(bind(&[Mod::Super], "F9", "not.an.action"));
        let bad = receipt_of(&reg, &conf, "essai", "2026-12-30T12:01:00Z");
        assert_eq!(bad.bad, 1, "a bind the block does not carry is missing");
        let mut list = Vec::new();
        for i in 0..8 {
            list = add_receipt(
                &list,
                Receipt {
                    at: format!("t{i}"),
                    rev: i,
                    n: 79,
                    bad: 0,
                    why: "x".to_owned(),
                },
            );
        }
        assert_eq!(list.len(), RECEIPTS_KEPT);
        assert_eq!(list[0].at, "t7");
        assert_eq!(list[5].at, "t2");
    }

    #[test]
    fn bind_for_finds_a_chord_and_parse_binds_reads_hyprland_lines() {
        let reg = default_registry();
        let b = bind_for(&reg, &[Mod::Super, Mod::Shift], "Tab").unwrap();
        assert_eq!(b.action, "deck.drawLast");
        let parsed = parse_binds(
            "  bind = SUPER SHIFT, N, exec, gnosix-ctl action notifications.dnd\nbindm = SUPER, mouse:272, movewindow\n# bind = SUPER, X, exec, no",
        );
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].modmask, 65);
        assert_eq!(parsed[0].key, "N");
        assert_eq!(parsed[0].dispatcher, "exec");
        assert_eq!(parsed[0].arg, "gnosix-ctl action notifications.dnd");
        assert_eq!(parsed[1].key, "mouse:272");
    }
}
