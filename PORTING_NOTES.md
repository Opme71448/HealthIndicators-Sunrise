# Porting notes

## Target

- Starling release: `v0.9.3`
- Starling release commit: `e8f7d1528fd3384287110e52b62f770e0bae0df6`
- Minecraft: Java Edition 26.3
- Output: Sunrise native `.smod`

## Reference

- Modrinth: https://modrinth.com/mod/health-indicators
- Source: https://github.com/AdyTech99/HealthIndicators
- License: LGPL-3.0

## Port checklist

- [ ] Generate a native project using the SDK for the exact Starling 0.9.3 build.
- [ ] Confirm the SDK exposes the client entity/render hooks needed by the feature.
- [ ] Implement entity health and armor extraction.
- [ ] Implement world-space health labels/bars.
- [ ] Add filters and configurable display options.
- [ ] Add key bindings and settings.
- [ ] Run `cargo sunrise-mod check`.
- [ ] Run `cargo sunrise-mod build` and test on Starling 0.9.3 ARM64.

## Important

The Sunrise modding guide requires using the generated manifest and pinned SDK. Do not invent hook names or edit the SDK pin manually. A repository README or source archive is not a built mod; only a successful build and in-game test can establish that the package works.
