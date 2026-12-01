# VOID — Command Center (Rune / Rust)

A native desktop UI prototype for the VOID school administration workspace. It uses the Rune GPU-rendered UI framework directly from Rust. The visual direction is an obsidian-black workspace with plasma cyan, ultraviolet, blue and magenta accents, glowing edges, compact data panels and the supplied VOID mark.

> **Important:** this package is currently a UI prototype. It uses illustrative sample values and local in-memory interactions. It does **not** connect to Supabase, upload or delete photos, invite users, edit the live school website, or write audit records. The interface deliberately shows the backend as disconnected. Do not use sample counts as school records.

## Rune source and pin

- Repository: <https://github.com/anomalyco/rune>
- Starting point: `examples/hello`
- Core API reference: `crates/rune/README.md`
- Examples index: `examples/README.md`
- Pinned `dev` revision: `d321d0d078a16133d0aede1128fe14fda8aa941e`

Rune is pre-release. The root `Cargo.toml` pins Rune and its required `[patch.crates-io]` dependencies to the same revision, as the official README requires.

## Included

- Six navigable screens: Overview, Photo Library, Website Content, Team Access, Audit Trail and Settings.
- Interactive navigation, chart range control, local preference switches and preview notices.
- KPI panels, custom GPU gradients, luminous borders and soft plasma shadows.
- The uploaded icon is embedded from `assets/void-icon.rgba` for exact rendering inside the UI. `assets/void-icon.png` is retained for desktop packaging.
- Headless UI tests for navigation and chart-period state.

## Build requirements

A computer with a recent Rust stable toolchain (`rustup`, `rustc` and `cargo`) is required. The Samsung tablet can store and edit this project, but this package is a **desktop** native app and the normal workflow is to compile it on a supported Windows, macOS or Linux computer.

Rune's current Windows guidance recommends the MSVC Rust target and the Visual Studio C++ Build Tools. Linux desktop builds also need the usual system graphics/windowing development libraries (including XKB and Wayland client libraries when building with those backends).

## Build and run

From this directory:

```bash
cargo check
cargo test
cargo run
```

Render the default UI headlessly and dump its element tree:

```bash
mkdir -p target
cargo run -- --snap target/void-overview.png --tree target/void-overview.json --scene overview
```

Render the other screens by changing `--scene` to `gallery`, `content`, `team`, `audit` or `settings`:

```bash
cargo run -- --snap target/void-gallery.png --tree target/void-gallery.json --scene gallery
```

Rune's headless CLI is included in debug builds. The official examples index documents `--snap`, `--tree` and the available command-line tooling.

## No-cost approach

This project does not require a paid UI toolkit, design subscription or proprietary rendering engine. Rune and the application source are open source; compilation and packaging are local. The cost of any future hosting, school backend, domains, backup retention or distribution accounts is separate and is not included here.

## Production integration still required

Before this can become a real VOID admin client, implement and independently review:

1. A typed API client for the secured VOID backend/Edge Functions; never put a Supabase secret/service-role key in this app.
2. Invitation-only sign-in, TOTP MFA, JWT/AAL2 verification and active membership checks.
3. Role-gated photo upload, publish, soft-delete and restore flows, with server-authoritative sequence allocation.
4. Revision-checked allowlisted website content editing.
5. Paginated published-photo delivery and server-signed URLs.
6. Live presence, audit history, session expiry, error handling, secure local credential handling and backup/recovery verification.
7. A school-approved release and security review before any student/staff data is used.

The current screens are intentionally disconnected from production so a click cannot accidentally change school data.

## App icon

`assets/void-icon.png` is the exact uploaded artwork. Native installers have platform-specific icon packaging steps (Windows `.ico`, macOS `.icns`, Linux `.desktop` icon metadata); the PNG is included as the source artwork and is also rendered in the UI sidebar.
