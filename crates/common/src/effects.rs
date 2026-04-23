use serde::{Deserialize, Serialize};

use crate::stats::StatKind;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EffectKind {
    Buff,
    Debuff,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusEffect {
    pub stat: StatKind,
    pub kind: EffectKind,
    pub turns_remaining: u8,
}

impl StatusEffect {
    pub fn new_buff(stat: StatKind, duration: u8) -> Self {
        Self {
            stat,
            kind: EffectKind::Buff,
            turns_remaining: duration,
        }
    }

    pub fn new_debuff(stat: StatKind, duration: u8) -> Self {
        Self {
            stat,
            kind: EffectKind::Debuff,
            turns_remaining: duration,
        }
    }

    pub fn tick(&mut self) -> bool {
        self.turns_remaining = self.turns_remaining.saturating_sub(1);
        self.turns_remaining == 0
    }
}

pub fn apply_effect(effects: &mut Vec<StatusEffect>, stat: StatKind, kind: EffectKind, duration: u8) {
    if let Some(existing) = effects.iter_mut().find(|e| e.stat == stat && e.kind == kind) {
        existing.turns_remaining = duration;
    } else {
        effects.push(StatusEffect {
            stat,
            kind,
            turns_remaining: duration,
        });
    }
}

pub fn tick_effects(effects: &mut Vec<StatusEffect>) {
    for effect in effects.iter_mut() {
        effect.turns_remaining = effect.turns_remaining.saturating_sub(1);
    }
    effects.retain(|e| e.turns_remaining > 0);
}

pub fn buff_multiplier(effects: &[StatusEffect], stat: StatKind) -> f64 {
    let has_buff = effects
        .iter()
        .any(|e| e.stat == stat && e.kind == EffectKind::Buff);
    let has_debuff = effects
        .iter()
        .any(|e| e.stat == stat && e.kind == EffectKind::Debuff);

    let mut mult: f64 = 1.0;
    if has_buff {
        mult += 0.25;
    }
    if has_debuff {
        mult -= 0.25;
    }
    mult.clamp(0.5, 2.0)
}
