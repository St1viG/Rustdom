use crate::effects::StatusEffect;
use crate::moves::{Effect, MoveCategory};
use crate::stats::StatKind;

pub fn calculate_damage(
    base_value: i32,
    category: MoveCategory,
    attacker_effects: &[StatusEffect],
    attacker_attack: i32,
    attacker_magic: i32,
    defender_effects: &[StatusEffect],
    defender_defense: i32,
) -> i32 {
    let (raw, reduction) = match category {
        MoveCategory::Physical => {
            let raw = base_value as f64 + attacker_attack as f64 * 0.8;
            let reduction = defender_defense as f64 * 0.5;
            let atk_mult = crate::effects::buff_multiplier(attacker_effects, StatKind::Attack);
            let def_mult = crate::effects::buff_multiplier(defender_effects, StatKind::Defense);
            (raw * atk_mult, reduction * def_mult)
        }
        MoveCategory::Magical => {
            let raw = base_value as f64 + attacker_magic as f64 * 0.9;
            let reduction = defender_defense as f64 * 0.25;
            let mag_mult = crate::effects::buff_multiplier(attacker_effects, StatKind::Magic);
            let def_mult = crate::effects::buff_multiplier(defender_effects, StatKind::Defense);
            (raw * mag_mult, reduction * def_mult)
        }
    };

    (raw - reduction).floor().max(1.0) as i32
}

pub fn calculate_heal(
    base_value: i32,
    caster_magic: i32,
    caster_effects: &[StatusEffect],
) -> i32 {
    let raw = base_value as f64 + caster_magic as f64 * 0.6;
    let mult = crate::effects::buff_multiplier(caster_effects, StatKind::Magic);
    (raw * mult).floor() as i32
}

pub fn xp_for_next_level(current_level: u8) -> u32 {
    match current_level {
        1 => 30,
        2 => 70,
        3 => 120,
        4 => 180,
        _ => 999,
    }
}

pub fn check_level_up(xp: u32, level: u8) -> bool {
    xp >= xp_for_next_level(level)
}

pub fn stat_boost_amount(stat: StatKind) -> i32 {
    match stat {
        StatKind::Health => 8,
        StatKind::Attack => 3,
        StatKind::Defense => 2,
        StatKind::Magic => 3,
    }
}

pub fn resolve_effects(
    effects: &[Effect],
    attacker_attack: i32,
    attacker_magic: i32,
    attacker_effects: &[StatusEffect],
    defender_defense: i32,
    defender_effects: &[StatusEffect],
) -> EffectResult {
    let mut result = EffectResult::default();

    for effect in effects {
        match effect {
            Effect::Damage { base_value, category } => {
                result.damage = calculate_damage(
                    *base_value,
                    *category,
                    attacker_effects,
                    attacker_attack,
                    attacker_magic,
                    defender_effects,
                    defender_defense,
                );
            }
            Effect::Heal { base_value } => {
                result.heal = calculate_heal(*base_value, attacker_magic, attacker_effects);
            }
            Effect::Buff { stat, duration } => {
                result.buffs.push((*stat, *duration));
            }
            Effect::Debuff { stat, duration } => {
                result.debuffs.push((*stat, *duration));
            }
            Effect::SelfDamage { amount } => {
                result.self_damage = *amount;
            }
            Effect::DrainLife { base_value } => {
                let dmg = calculate_damage(
                    *base_value,
                    MoveCategory::Magical,
                    attacker_effects,
                    attacker_attack,
                    attacker_magic,
                    defender_effects,
                    defender_defense,
                );
                result.damage = dmg;
                result.heal = dmg;
            }
        }
    }

    result
}

#[derive(Debug, Clone, Default)]
pub struct EffectResult {
    pub damage: i32,
    pub heal: i32,
    pub self_damage: i32,
    pub buffs: Vec<(StatKind, u8)>,
    pub debuffs: Vec<(StatKind, u8)>,
}
