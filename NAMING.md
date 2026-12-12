# Naming

## Canonical public names

Use these spellings in authored public copy:

- `gnosix` — project/system identity.
- `gnos.ux` — native product presentation and UX domain.
- `in.gnu.os` — system-service/authority identity.
- Cabinet — Gnosix native file picker identity; the freedesktop FileChooser names remain wire-level contracts.
- `gnusnip` — capture/snip product identity.
- `gnoshow` — rear-plane/wallpaper rendering component.
- `gnu6.live` — public web/service surface where relevant.
- `gnu.in.labs` — legal/company identity where relevant; it is not required as a GitHub organization namespace.
- Agnosix — the web counterpart of the Gnosix desktop: the persistent interface shell of the web platform, built on the `in.gnu6` engine (forge project `gnu6/desk`). It also serves as the mock-up of the native desktop. Gnosix is the native Rust/GPUI counterpart. Decided 2026-12-12.

## Platform surfaces

The web site and the web platform are built from the `in.gnu6` engine and share the one Agnosix shell (extrusion, space-aware composition).

| Surface | Lab hostname | Role |
|---|---|---|
| site | `gnu6.lab.local` | public web surface, published as `gnu6.live` |
| platform | `in.gnu6.lab.local` | interactive platform hosting users and the services the operator chooses; formerly planned as `in.gnu6.live` |

`*.lab.local` names are lab hostnames, not public copy. Decided 2026-12-12.

## Donor prototypes

`docs/prototypes/decklabv2` and `docs/prototypes/decklabv3` (« decklab ») are the HTML prototypes Agnosix grew from. After their remaining lots (M3–M5) are ported into `gnu6/desk`, decklabv3 is frozen as a donor. It is then cited only as provenance (see Historical names). Decided 2026-12-12.

The canonical GitHub project namespace is `tension-atoi/gnosix`.

## Technical identifiers

Crate names, environment variables, protocol constants, historical filenames, evidence identifiers, and machine-readable keys may use casing or legacy tokens required by their technical contract. Do not bulk-search-and-replace identifiers merely to make them resemble display copy.

Examples such as `GNOSIX_R13_QUALIFY_ACTIVE_WORKSPACE` are protocol or evidence identifiers, not branding guidance.

## Historical names

Former names may appear only when a document is explicitly describing historical provenance, a donor, a superseded artifact, or a byte-preserved record. Historical spelling is not current product naming.

A new public document should not reintroduce former platform names as aliases, headings, or explanatory shortcuts.

## Repository naming rule

Public prose uses current names. Machine contracts preserve exact identifiers. Evidence preserves provenance. When those goals conflict, add explicit context rather than rewriting historical bytes.
