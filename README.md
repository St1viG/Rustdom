# Grid Knight RPG

A turn-based RPG with grid-based combat, built entirely in Rust. Pixel art sprites rendered directly in the terminal using half-block characters.

Built for the **Nordeus Job Fair 2026 Full Stack Challenge**.

## How to Run

```bash
# Terminal 1: start the server
cargo run --bin server

# Terminal 2: start the game
cargo run --bin client
```

## Tech Stack

- **Client:** Ratatui + Crossterm (TUI with pixel art rendering)
- **Server:** Axum (REST API for game config and monster AI)
- **Shared:** Common crate for types, damage formulas, combat logic
- **Language:** Rust

## The Game

Fight through 5 monsters as a Knight. Turn-based combat on a 3x3 grid with real-time dodge and parry mechanics.

- Position matters -- dodge skillshots or parry them for a timing-based reward
- Learn monster moves after defeating them, equip up to 4 at a time
- Choose which stat to boost on level up
- HP carries over between fights

See `ROADMAP.md` for full game design details.
