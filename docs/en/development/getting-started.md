# Getting Started

## Prerequisites

- Node.js `>=24 <25`
- pnpm `>=11 <12`
- A current Rust toolchain
- Platform prerequisites for Tauri 2

Confirm the JavaScript toolchain:

```bash
node --version
pnpm --version
```

Confirm the Rust toolchain:

```bash
rustc --version
cargo --version
```

## Install

```bash
pnpm install
```

The repository uses the package manager version declared in `package.json`.
Avoid generating lockfile changes with another package manager.

## Development Modes

Start the frontend development server:

```bash
pnpm run dev
```

This is a standalone frontend entry, not complete desktop process
orchestration. It prefers port `40755`; Rsbuild may retain another available
local port when that port is occupied.

Start the complete desktop application through the unified launcher:

```bash
pnpm run app:dev
```

The `development-launcher` starts and holds one Rsbuild server before creating
the Tauri child. It passes the actual `http://localhost:<port>/` target through
an in-memory Tauri config merge, disables the configured duplicate
`beforeDevCommand`, forwards `SIGINT` or `SIGTERM` once, and closes the server
when Tauri exits or fails. If Rsbuild cannot listen, Tauri is not started. If
Tauri cannot start, the server is closed and the launcher returns a bounded
nonzero diagnostic. Running the Tauri CLI directly is not a maintained complete
desktop-development entry because it bypasses this ownership and cleanup.

For the feature-enabled Plugin Development Mode build, use the dedicated
command. It reuses the same launcher while adding only the existing frontend
capability, Rust feature, and Host-private startup root:

```bash
pnpm run dev:plugin-development-mode
```

Preview a production frontend build:

```bash
pnpm run build
pnpm run preview
```

Build a desktop bundle:

```bash
pnpm exec tauri build
```

Place final lensX desktop bundles, plugin `.lxp` files, and accompanying
delivery files in the repository-root `.release/` directory, which Git ignores.
Tauri writes bundles to its native build directory; collect the final artifacts
there after a successful build. From the repository root, the current macOS
Apple Silicon build and two official plugins can be collected with:

```bash
mkdir -p .release
ditto src-tauri/target/release/bundle/macos/lensx.app .release/lensx.app
cp src-tauri/target/release/bundle/dmg/lensx_0.1.0_aarch64.dmg .release/
node packages/plugin-cli/bin/lensx-plugin.mjs pack --project plugins/config-lens --no-build --output .release/dev.lensx.config-lens-0.1.0.lxp
node packages/plugin-cli/bin/lensx-plugin.mjs pack --project plugins/translation --no-build --output .release/dev.lensx.translation-0.1.0.lxp
```

Use the actual version and architecture in artifact filenames when they differ.
`--no-build` uses the fresh plugin builds produced by Tauri's workspace build
hook. Keep compiler intermediates in their normal build directories. The public
plugin CLI still supports its ordinary default output; use explicit `--output`
for this repository's `.release/` deliveries.

### macOS signing and Input Monitoring

For upgrades distributed to the same users, keep the bundle identifier
(`com.dizzrt.lensx`) and a signing identity with compatible designated
requirements across releases. An ad hoc signature can bind macOS privacy
decisions to a specific build. Users may need to authorize the new copy even
if the old entry still appears enabled. See
[Apple's code signing requirements](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements).
Local builds still use the command above.

If a saved double tap needs permission, open **System Settings → Privacy &
Security → Input Monitoring** and enable the copy of lensX you run. If its
switch is already on, quit lensX completely with `Cmd+Q` and reopen it.
If the issue persists, quit again, remove only the old lensX entry with
`−`, add the current app with `+` (for example, `/Applications/lensx.app`),
enable it and restart as prompted. Return to **Settings → Shortcuts** in
lensX and use **Check again** if the warning remains. The saved bindings
do not need to be recreated. If monitoring is temporarily unavailable,
leave any password field and check again before changing permissions.

## Repository Map

- `src/` — React and TypeScript frontend source.
- `tests/` — frontend and DOM-oriented tests.
- `src-tauri/` — Rust and Tauri desktop source and configuration.
- `packages/plugin-contract` — public Manifest Contract package.
- `packages/*` — other public workspace packages when a package manifest is present.
- `plugins/*` — official plugin workspace packages when present.
- `examples/plugins/*` — example plugin workspace packages when present.
- `examples/plugin-contract-consumer` — non-workspace external tarball consumer example.
- `public/` and `static/` — frontend assets and HTML input.
- `docs/en/` — canonical English implementation and architecture documents.
- `docs/zh/` — matching Simplified Chinese documents.
- `openspec/specs/` — stable capability requirements, when present.
- `openspec/changes/` — proposed and in-progress changes.

The root application remains a private workspace package. See
[Plugin Workspace](plugin-workspace.md) before adding a package to one of the
supported member locations.

## First Contribution

1. Read `AGENTS.md`.
2. Start at `docs/en/index.md`.
3. Inspect relevant stable specs and active changes.
4. Verify the current code path and existing tests.
5. Use OpenSpec before implementing meaningful behavior, architecture, or
   contract changes.
6. Update tests and both documentation languages with the implementation.
7. Run the required validation described in `validation.md`.

## Environment Troubleshooting

If an installed executable is unavailable from `PATH`, load the interactive
shell configuration before retrying:

```bash
source ~/.zshrc
```

Do not replace the declared Node, pnpm, or Rust toolchain requirements with
machine-specific assumptions.
