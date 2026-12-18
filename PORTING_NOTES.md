# Porting notes

## Target

- Starling release: `v0.9.3`
- Starling release commit: `e8f7d1528fd3384287110e52b62f770e0bae0df6`
- Minecraft: Java Edition 26.3
- Output: Sunrise native `.smod`
- Target device build: Android ARM64

## Reference and licence

- Modrinth: https://modrinth.com/mod/health-indicators
- Source: https://github.com/AdyTech99/HealthIndicators
- Licence: LGPL-3.0-only

## Confirmed render hooks in Starling v0.9.3 source

The Starling v0.9.3 source declares these client hooks in `crates/sunrise-mod-vocab/src/hooks/`:

- `render_living_pre`: before a mob/player model and layers are drawn; exposes a `MobRender`, draw context, mutable model edit and cancellation flag.
- `render_living_post`: after a living entity's model and layers; exposes a `MobRender`, optional final `FrameModel`, and draw context.

These names are confirmed from the v0.9.3 source, not guessed. The generated pinned SDK still needs to be queried for the complete public Rust signatures and available drawing/health accessors before implementation.

## Port checklist

- [x] Identify the Starling v0.9.3 source commit.
- [x] Confirm the living-entity pre/post render hook declarations in that source.
- [ ] Generate and check the project against the exact v0.9.3 SDK.
- [ ] Read the generated API signatures and health/armor accessors.
- [ ] Implement health and armor extraction.
- [ ] Implement world-space health labels/bars.
- [ ] Add filters, styles and configuration.
- [ ] Add key bindings and settings.
- [ ] Build the native `.smod`.
- [ ] Test on Starling 0.9.3 ARM64.

## Build status

The GitHub Actions workflow now installs the mod tool from the Starling v0.9.3 source commit, generates a native project pinned to that commit, queries the confirmed render hooks, and attempts a starter package build. It has not produced a verified artifact yet; no successful workflow run or in-game test is confirmed.

A README or source archive is not a built mod. Do not call the package ready until the build succeeds and it is tested in Starling.

## Licence obligations

If upstream Health Indicators code is adapted, retain its copyright and LGPL-3.0-only notices, provide the corresponding source and comply with the licence's modification and distribution terms.
