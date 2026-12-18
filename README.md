# Health Indicators — Sunrise / Starling

A native Sunrise mod port of [Health Indicators](https://modrinth.com/mod/health-indicators), targeting **Starling v0.9.3** (Minecraft Java 26.3).

## Planned features

- Floating health display for living entities
- Hearts or numeric health, with optional percentage
- Optional armor indicator
- Filters for players, hostile/passive mobs, names, distance and viewed/attacked entities
- Adjustable display size and vertical offset
- Toggle and configuration controls

## Compatibility

- Target: Starling v0.9.3 / Sunrise
- Package: native `.smod`
- Platform target: Android ARM64 (Starling)

## Build status

**Port setup only — no working `.smod` has been built yet.** Native Sunrise mods must be generated and checked against the exact SDK build they target. The source project and build must pass `cargo sunrise-mod check` and `cargo sunrise-mod build` before a release is called ready.

## Upstream project and license

The feature reference is [AdyTech99/HealthIndicators](https://github.com/AdyTech99/HealthIndicators), licensed under **LGPL-3.0**. Any adapted upstream code must retain its copyright and license notices. This port will keep the required LGPL notices.

## Development

See [PORTING_NOTES.md](PORTING_NOTES.md) for the port checklist and compatibility notes.
