<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/gnosix-hero-dark.svg">
  <img alt="gnosix — local-first Linux computing platform. On the right, an output whose Bar travels from edge to edge, its modules riding with it." src=".github/assets/gnosix-hero-light.svg" width="100%">
</picture>

<p align="center">
  <a href="docs/status/STATUS.md"><b>Status</b></a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="ARCHITECTURE.md"><b>Architecture</b></a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="AUTHORITY.md"><b>Authority</b></a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="docs/evidence/README.md"><b>Evidence</b></a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="docs/reference/RELEASE-POLICY.md"><b>Releases</b></a>&nbsp;&nbsp;·&nbsp;&nbsp;<a href="CONTRIBUTING.md"><b>Contributing</b></a>
</p>

> [!NOTE]
> **Development state:** Experimental.
>
> Gnosix 26.11 « Ardoise » is the first public release: a desktop shell in daily use by its author, not yet offered as a finished desktop for others. Versions are named by year and month ([release policy](docs/reference/RELEASE-POLICY.md)).

<br>

## What gnosix is

**A desktop that can show its work.** gnosix draws a complete desktop shell on Hyprland in native Rust and GPUI. It is built on one discipline: the shell **paints**, it does not **own**.
- What the desktop is comes from fresh compositor observation.
- What it remembers lives behind typed, durable contracts.
- What it changes goes through narrow authorities that authenticate their callers.

Every surface states how far it has been proven.

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>Native, and quiet</h3>
      Rust and GPUI, drawing native Wayland surfaces. Nothing redraws at rest. Motion runs on 4&nbsp;ms deadlines at the output's own refresh rate, measured at 75 and 165&nbsp;Hz.
    </td>
    <td width="33%" valign="top">
      <h3>Bounded authority</h3>
      Presentation reads projections and never holds a writer. When the shell changes the desktop, it does so through a named <code>in.gnu.os</code> authority with typed targets: workspace activation, application launch, profile writes.
    </td>
    <td width="33%" valign="top">
      <h3>Evidence before claims</h3>
      Code that exists proves nothing on its own. Each capability is <b>PROVEN</b>, <b>QUALIFIED</b> or <b>SOURCE&#8209;QUALIFIED</b>, and the board below cannot fall behind the status file.
    </td>
  </tr>
</table>

## Current status

### The shell

| | | |
| :-- | :-- | :-- |
| **Bar**<br><sub>On any edge of any output. It travels between edges along the frame, and its modules can be reordered by dragging.</sub> | **Deck & AppStack**<br><sub>Pinned and running applications. A catalogue search that launches through the launch authority.</sub> | **Settings**<br><sub>One surface for the Bar, the Deck, displays (with keep-or-revert), default applications, language and wallpaper.</sub> |
| **Utilities & OSD**<br><sub>Quick toggles, brightness (backlight and DDC/CI) and volume, with an on-screen display.</sub> | **Workspaces**<br><sub>A manager extruded from the Bar, with live thumbnails held in memory only.</sub> | **Notifications**<br><sub>The session's <code>org.freedesktop.Notifications</code> service, with per-application rules.</sub> |
| **Session & lock**<br><sub>Lock, suspend, log out, reboot and power off through logind. A PAM lock screen with idle lock.</sub> | **Dashboard**<br><sub>Calendar, media controls (MPRIS) and system resources, opened from the clock.</sub> | **Desktop**<br><sub>Wallpaper and desktop modules on each output. English and French throughout.</sub> |

### Claim boundary

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/gnosix-claims-dark.svg">
  <img alt="The claim boundary of gnosix 26.11 « Ardoise »: each capability of the shell and of the system underneath, with its proof state." src=".github/assets/gnosix-claims-light.svg" width="100%">
</picture>

<sub>Drawn by <code>tools/readme_assets.py</code> from <a href="docs/status/STATUS.md"><code>docs/status/STATUS.md</code></a>, which holds each claim's exact boundary. <code>cargo xtask ci</code> fails when the board falls behind the status file.</sub>

**Still open:**
- whole-product acceptance;
- the author's review of the QUALIFIED surfaces;
- a human review of screen-reader usability;
- keyboard control of the Bar in the default product;
- third-party mods, which come after a threat model.

No stable end-user release is claimed.

## Architecture

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/gnosix-planes-dark.svg">
  <img alt="Four planes: semantic observation, durable state, presentation and mutation authority, plus an independent rendering plane. Passing data between planes does not transfer authority between them." src=".github/assets/gnosix-planes-light.svg" width="100%">
</picture>

| Domain | Role |
| :-- | :-- |
| `gnosix-desktop-model` | Deterministic, authority-neutral desktop semantics: outputs, workspaces, surfaces, reconciliation. |
| `gnosix-hyprland` | Hyprland observation and bounded integration. Fresh snapshots are truth; events only wake the reader. |
| `gnos.ux` | Native presentation. `gnos-ux-scene` composes the Bar, Deck, AppStack and every surface through GPUI on Wayland. |
| `in.gnu.os` | Narrow system authorities: durable output identity, profiles, typed activation, the keyboard layout. |
| `gnoshow` | An independent rear-plane renderer with its own failure domain. |

The boundaries are written down in [ARCHITECTURE.md](ARCHITECTURE.md), and who may change what is ledgered in [AUTHORITY.md](AUTHORITY.md).

## Build and inspect

The Rust toolchain is pinned in `rust-toolchain.toml`. On Ubuntu 24.04, CI provisions `build-essential`, `pkg-config`, Wayland, EGL, Vulkan, XKB, Freetype and Fontconfig development packages, and the D-Bus headers. It then runs the same repository-owned contract as a local checkout.

```bash
cargo xtask explain      # every check, its class, and why it exists
cargo xtask ci           # repository-hermetic: the pre-push contract GitHub CI repeats
cargo xtask native       # adds host-native builds and tests: GPUI, Wayland, a private D-Bus
cargo xtask provenance   # a machine-readable record of what ran, on what
```

`cargo xtask verify` adds host and live checks. Run it only where those checks, and any host interaction they need, are appropriate and authorized.

<details>
<summary><b>Repository map</b></summary>

<br>

| Path | Contents |
| :-- | :-- |
| `crates/gnos-ux-*` | Presentation: the scene, surfaces, SDK, and the scene's clients for each authority. |
| `crates/gnos-*` | Shell modules: audio, network, Bluetooth, power, lock, notifications, clock, text, icons, i18n. |
| `crates/gnosix-*` | The desktop model, Hyprland integration, input, the application catalogue and launch, the keyboard executor. |
| `crates/in-gnu-os-*` | Authorities and their contracts: activation, caller authentication, output identity, profiles, settings. |
| `crates/gnoshow` | The rear-plane renderer. |
| `xtask/` | The qualification contract behind every command above. |
| `docs/status/` | The public claim boundary. |
| `docs/evidence/` | How source, runtime, installed-path and operator evidence are read. |

</details>

## Evidence

| State | Means |
| :-- | :-- |
| **PROVEN** | Qualified in source, and observed working in the author's live session, confirmed by the author. |
| **QUALIFIED** | Qualified in source and in an isolated nested Wayland session, and deployed; the author's confirmation is pending. |
| **SOURCE-QUALIFIED** | Contracts and invariants exercised in source; broader runtime behaviour is not implied. |
| **EXPERIMENTAL** | Active work with a limited claim. |
| **OPEN** | A named obligation remains unresolved. |

A claim is never promoted because code exists, a process is running, or a document says it should work. Start with [docs/status/STATUS.md](docs/status/STATUS.md) for the current boundary and [docs/evidence/README.md](docs/evidence/README.md) for how each kind of evidence is read. The large engineering evidence corpus is provenance, not the product interface.

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and [AGENTS.md](AGENTS.md) before changing architecture- or authority-sensitive code.

## License

First-party gnosix code and documentation are licensed under the **MIT License**. The policy changed on 2026-10-10; versions already distributed under the GPL keep their existing permissions. Bundled third-party material keeps its own terms; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

<br>

<p align="center"><sub>gnosix · 26.11 « Ardoise » · local-first, evidence-first</sub></p>
