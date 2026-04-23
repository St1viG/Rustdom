# Grid Knight RPG

Turn-based RPG with grid-based combat, built in Rust for the Nordeus Job Fair 2026 Full Stack Challenge.

## Architecture

Cargo workspace with 3 crates:
- `crates/common/` -- shared types, game logic, damage formulas, protocol types (no async, no UI)
- `crates/server/` -- Axum REST API on `127.0.0.1:3000`. Two endpoints: `GET /run/config`, `POST /monster/move`
- `crates/client/` -- Ratatui TUI with pixel art sprites via half-block characters, crossterm input, reqwest HTTP

## Commands

```bash
# Build everything
cargo build

# Run server (terminal 1)
cargo run --bin server

# Run client (terminal 2)
cargo run --bin client

# Run tests
cargo test

# Check lints
cargo clippy

# Format
cargo fmt
```

## Code Conventions

- All game types (stats, moves, effects, grid, characters) live in `common` -- never duplicate them in server or client
- Protocol types (`RunConfigResponse`, `MonsterMoveRequest/Response`) are the HTTP contract -- changes must be coordinated between server and client
- Damage formulas and combat resolution are pure functions in `common/src/combat.rs`
- Monster AI logic is server-side only (`server/src/monster_ai.rs`)
- Client rendering uses half-block pixel art (`▀` with truecolor fg/bg) -- NOT standard ratatui bordered widgets
- Sprites are stored as color arrays in `client/src/assets/`
- The event loop uses dynamic tick rates: 60 FPS during reaction/parry phases, 30 FPS during battle, 15 FPS in menus

## Game Design Reference

Full game design, all 20 moves, monster stats, damage formulas, and implementation roadmap are in `ROADMAP.md`.

## Key Design Decisions

- HP carries over between fights (roguelike style)
- 3x3 grid per side, adjacent-only movement (up/down/left/right)
- Moves have weight: Light (2 steps), Moderate (1 step), Heavy (locked)
- Some skills cannot be paired with reposition in one turn
- Some skillshots are position-relative (glued to player position)
- Monsters reposition each turn (server decides)
- Player can dodge or parry incoming skillshots in <1 second reaction window
- Buffs/debuffs: 2-turn duration, no stacking, refresh on re-apply
- On level up: player chooses which stat to boost
- 4 equipped move slots, learned moves go to a pool

- Dont add Coauthored by claude in commit messages
