# Nordeus Job Fair 2026 -- Full Stack RPG Challenge

**Deadline: May 3rd, 2026**

Turn-based RPG with grid-based positioning, skillshot attacks, real-time dodge/parry mechanics, and pixel art sprites rendered in the terminal via half-block characters. Rust full-stack: Ratatui TUI client + Axum REST server.

---

## Architecture

### Cargo Workspace

```
nordeusJobFairChallenge/
  Cargo.toml              # workspace root
  crates/
    common/               # shared types & game logic (no async, no UI)
    server/               # Axum REST API (monster AI, run config)
    client/               # Ratatui TUI (rendering, input, sprites)
  assets/
    sprites/              # PNG sprite sheets from spec
```

### Dependencies

| Crate    | Dependencies                                                    |
|----------|-----------------------------------------------------------------|
| common   | serde, serde_json                                               |
| server   | common, axum 0.8, tokio, serde, serde_json, rand 0.9           |
| client   | common, ratatui 0.30, crossterm 0.29, reqwest 0.13, tokio, serde, serde_json, image 0.25 |

---

## Server API

### `GET /run/config`

Returns full run configuration. Called once at run start.

```json
{
  "hero": {
    "name": "Knight",
    "stats": { "max_health": 50, "attack": 8, "defense": 6, "magic": 5 },
    "starting_moves": ["slash", "shield_up", "battle_cry", "second_wind"],
    "starting_position": { "row": 1, "col": 1 }
  },
  "monsters": [ /* 5 MonsterDefinitions with stats, movesets, xp_reward */ ]
}
```

### `POST /monster/move`

Receives battle state, returns monster's action. (Spec says GET but POST is cleaner for JSON body.)

```json
// Request
{
  "hero_state": { "current_hp": 45, "position": {"row": 1, "col": 2}, "active_effects": [...] },
  "monster_state": { "current_hp": 80, "position": {"row": 0, "col": 0}, ... },
  "turn_number": 3
}

// Response
{
  "chosen_move": { "id": "flame_breath", ... },
  "targeting": { "Skillshot": { "targeted_tiles": [{"row":0,"col":0}, {"row":0,"col":1}, {"row":0,"col":2}] } },
  "new_monster_position": { "row": 1, "col": 2 }
}
```

---

## Combat System

### Turn Flow

1. Player **selects a move** (from 4 equipped)
2. Player either moves first, then attacks, or vice versa (some skills cannot be paired with reposition in one turn)
3. If player used skillshot, **aim phase** -- arrow keys to position pattern on monster grid, Enter to lock - if the move allows (some skills are glued to players position ~ ie 2 tiles in front of the player)
4. End move
6. Monster's reposition and attack **resolves**:
   - Direct: auto-hit, no counterplay
   - Skillshot: **reaction phase** (<1 sec) -- player can DODGE (arrow keys) or PARRY (Space -> timing slider)
7. Buffs/debuffs **tick down**
8. Next turn

### Damage Formulas

**Physical:** `max(1, floor((base + atk * 0.8) * buff_mult - def * 0.5 * def_buff_mult))`
**Magic:** `max(1, floor((base + mag * 0.9) * buff_mult - def * 0.25 * def_buff_mult))`
**Healing:** `floor((base + mag * 0.6) * buff_mult)`
**Buff multiplier:** +0.25 per buff, -0.25 per debuff, clamped [0.5, 2.0]

### Move Weight -> Movement

| Weight   | Movement Allowed |
|----------|------------------|
| Light    | 2 adjacent steps |
| Moderate | 1 adjacent step  |
| Heavy    | Locked in place  |

Adjacent = up/down/left/right only. No diagonals.

### Base Values

| Tier     | base_value | Examples                          |
|----------|------------|-----------------------------------|
| Light    | 5          | Drain Life, Web Throw, Mana Drain |
| Moderate | 12         | Slash, Bite, Firebolt             |
| Heavy    | 20         | Shadow Bolt, Pounce, Flame Breath |
| Heal     | 15         | Second Wind                       |

### Buff/Debuff Rules

- Duration: always 2 turns
- No stacking: re-applying refreshes duration only
- Max 1 buff + 1 debuff per stat per entity
- Buff + debuff on same stat cancel out (1.0x)

---

## All 20 Moves

### Knight (Hero Defaults)

| Move        | Type     | Targeting | Effect                 | Weight   | Base |
|-------------|----------|-----------|------------------------|----------|------|
| Slash       | Physical | Direct    | Moderate damage        | Moderate | 12   |
| Shield Up   | --       | Self      | Buff Defense 2t        | Light    | --   |
| Battle Cry  | --       | Self      | Buff Attack 2t         | Light    | --   |
| Second Wind | Magic    | Self      | Heal                   | Light    | 15   |

### Witch

| Move        | Type  | Targeting        | Effect                          | Weight   | Base |
|-------------|-------|------------------|---------------------------------|----------|------|
| Shadow Bolt | Magic | Skillshot(Cross) | Heavy damage                    | Heavy    | 20   |
| Drain Life  | Magic | Direct           | Light dmg + self-heal same amt  | Moderate | 5    |
| Curse       | --    | Direct           | Debuff hero Attack 2t           | Light    | --   |
| Dark Pact   | --    | Self             | Buff Magic 2t, costs 8 HP       | Light    | 8    |

### Giant Spider

| Move      | Type     | Targeting          | Effect                          | Weight   | Base |
|-----------|----------|--------------------|---------------------------------|----------|------|
| Bite      | Physical | Direct             | Moderate damage                 | Moderate | 12   |
| Web Throw | Physical | Skillshot(LShape)  | Light dmg + debuff Defense 2t   | Moderate | 5    |
| Pounce    | Physical | Skillshot(Single)  | Heavy damage                    | Heavy    | 20   |
| Skitter   | --       | Self               | Buff Defense 2t                 | Light    | --   |

### Dragon

| Move          | Type     | Targeting       | Effect                | Weight   | Base |
|---------------|----------|-----------------|-----------------------|----------|------|
| Flame Breath  | Magic    | Skillshot(Row)  | Heavy damage          | Heavy    | 20   |
| Claw Swipe    | Physical | Direct          | Moderate damage       | Moderate | 12   |
| Intimidate    | --       | Direct          | Debuff Attack 2t      | Light    | --   |
| Dragon Scales | --       | Self            | Buff Defense 2t       | Light    | --   |

### Goblin Warrior

| Move        | Type     | Targeting          | Effect                          | Weight   | Base |
|-------------|----------|--------------------|---------------------------------|----------|------|
| Rusty Blade | Physical | Direct             | Moderate damage                 | Moderate | 12   |
| Dirty Kick  | Physical | Skillshot(TShape)  | Light dmg + debuff Defense 2t   | Moderate | 5    |
| Frenzy      | --       | Self               | Buff Attack 2t                  | Light    | --   |
| Headbutt    | Physical | Skillshot(Single)  | Heavy damage                    | Heavy    | 20   |

### Goblin Mage

| Move         | Type  | Targeting         | Effect                         | Weight   | Base |
|--------------|-------|-------------------|--------------------------------|----------|------|
| Firebolt     | Magic | Skillshot(Single) | Moderate damage                | Moderate | 12   |
| Arcane Surge | --    | Self              | Buff Magic 2t                  | Light    | --   |
| Mana Drain   | Magic | Direct            | Light dmg + debuff Magic 2t    | Moderate | 5    |
| Hex Shield   | --    | Self              | Buff Defense 2t                | Light    | --   |

---

## Skillshot Patterns

```
Single:     Cross:      Row:        LShape:     TShape:
 . . .       . X .       X X X       X . .       . X .
 . X .       X X X       . . .       X . .       X X .
 . . .       . X .       . . .       X X .       . . .
```

---

## Monster Stats & Encounter Order

| #  | Monster        | HP  | ATK | DEF | MAG | XP Reward |
|----|----------------|-----|-----|-----|-----|-----------|
| 1  | Goblin Warrior | 35  | 7   | 4   | 2   | 30        |
| 2  | Giant Spider   | 45  | 9   | 5   | 3   | 40        |
| 3  | Goblin Mage    | 40  | 5   | 5   | 10  | 50        |
| 4  | Witch          | 55  | 4   | 6   | 13  | 60        |
| 5  | Dragon         | 75  | 14  | 10  | 12  | 0 (final) |

## Hero Progression

**Level 1 base:** HP 50, ATK 8, DEF 6, MAG 5

**On level up (player chooses ONE):**
- HP: +8, ATK: +3, DEF: +2, MAG: +3

**XP thresholds:**

| Level | XP Required | Reached After  |
|-------|-------------|----------------|
| 2     | 30          | Goblin Warrior |
| 3     | 70          | Giant Spider   |
| 4     | 120         | Goblin Mage    |
| 5     | 180         | Witch          |

Exactly 1 level-up per encounter. 4 stat choices before Dragon.

**Replay:** 50% XP on replays + chance to learn another move. Cannot learn same move twice.

---

## Parry Mechanic

750ms sweep. Press Space to lock in.

```
|---MISS---|---PARTIAL---|==PERFECT==|---PARTIAL---|---MISS---|
0ms       150ms         300ms    450ms           600ms       750ms
```

- Perfect: 0 damage
- Partial: 50% damage
- Miss/No input: Full damage

---

## Monster AI

Weighted scoring: damage potential, heal urgency, buff/debuff value, kill potential, skillshot accuracy, anti-repetition. Per-monster personality weights (aggression, caution, buff preference).

---

## Visual Rendering

### Half-Block Pixel Art Sprites

Uses `▀` with truecolor fg/bg for 2 vertical pixels per terminal cell.
Spec's PNG sprites loaded via `image` crate, converted to color arrays.

### Animation System

| Animation    | Duration | Effect                                    |
|--------------|----------|-------------------------------------------|
| AttackSlide  | ~400ms   | Sprite shifts toward target, returns      |
| TakeDamage   | ~200ms   | Sprite flashes red 3 times                |
| Heal         | ~300ms   | Sprite glows green 2 pulses               |
| Dodge        | ~200ms   | Smooth interpolation between grid tiles   |
| Death        | ~500ms   | Flicker 5 times, fade out                 |

### Battle Screen Layout

Top-down view. Sprites render inside 3x3 grid tiles.

```
                          Turn 4

   Knight  Lv.3                      Giant Spider
   ████████████░░░  67/100     ██████████░░░░ 83/100
   ATK 14 ^  DEF 11  MAG 9    ATK 10  DEF 8  MAG 15

  +------+------+------+     +------+------+------+
  |      |      |      |     |      |      |      |
  +------+------+------+     +------+------+------+
  |      | [KN] |      |     |      |      | [SP] |
  +------+------+------+     +------+------+------+
  |      |      |      |     |      |      |      |
  +------+------+------+     +------+------+------+
       YOUR BOARD                 ENEMY BOARD

  > Slash [** Phys]   Shield Up    Battle Cry    Second Wind
  --------------------------------------------------------
  Turn 3: You used Slash. Hit! 12 dmg.
  Turn 3: Spider used Pounce! You dodged!
```

### Key Bindings

| Key   | Menu    | Map     | Battle  | Aiming  | Reaction | Parry  |
|-------|---------|---------|---------|---------|----------|--------|
| Arrows| Nav     | --      | Log     | Aim     | Dodge    | --     |
| 1-4   | --      | --      | Move    | --      | --       | --     |
| Enter | Confirm | Battle  | Confirm | Fire    | --       | --     |
| Space | --      | --      | --      | --      | Parry    | Strike |
| m     | --      | Moves   | --      | --      | --       | --     |
| Esc   | --      | --      | --      | Cancel  | --       | --     |
| q     | Quit    | Quit    | Forfeit | --      | --       | --     |

---

## Implementation Phases

### Phase 1: Foundation (~1 day)
- [x] Set up Cargo workspace
- [ ] Implement `common` crate: stats, grid, moves, effects, character, combat, protocol
- [ ] Unit tests for damage formula, affected_tiles(), buff multiplier

### Phase 2: Server (~1 day)
- [ ] game_data.rs -- all 5 monsters, 20 moves, hero defaults
- [ ] monster_ai.rs -- weighted scoring, skillshot aiming, repositioning
- [ ] routes.rs + main.rs -- wire up endpoints
- [ ] Test with curl

### Phase 3: Sprite & Rendering Engine (~1-2 days)
- [ ] Half-block pixel art renderer (ui/sprite.rs)
- [ ] Load PNG sprites, convert to color arrays
- [ ] Grid tile renderer -- tiled floor with sprites in cells
- [ ] Animation state machine (ui/animation.rs)

### Phase 4: Client Core (~1 day)
- [ ] api.rs -- reqwest calls to server
- [ ] app.rs -- App struct, Screen state machine
- [ ] input.rs -- key mapping
- [ ] Event loop with dynamic FPS

### Phase 5: Game Screens (~2-3 days)
- [ ] Main menu
- [ ] Map/run overview + move management
- [ ] Battle screen -- grids, sprites, HP bars, move selection, battle log
- [ ] Aiming phase
- [ ] Dodge/parry reaction phase
- [ ] Post-battle (XP, level up, move learned)
- [ ] Victory screen

### Phase 6: Polish & Animations (~1-2 days)
- [ ] Attack, damage, heal, dodge, death animations
- [ ] Danger tile flashing
- [ ] Battle log styling
- [ ] Move tooltips
- [ ] Game balancing pass
- [ ] Edge case testing

---

## Verification

1. `cargo run --bin server` + `curl localhost:3000/run/config` -- verify JSON
2. Unit tests for combat math, grid patterns, buff system
3. Full playthrough: all 5 encounters, XP/leveling, move learning, dodge/parry
4. Edge cases: death, retry, replay, move management overflow
