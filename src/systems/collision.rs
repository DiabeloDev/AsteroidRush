use bevy::prelude::*;

use crate::audio::Sound;
use crate::clock::Clock;
use crate::components::{Hit, Player, Rock};
use crate::config::{
    BURST_SHIELD_BREAK, COL_NEAR, COL_SHIELD, COL_SMASH, PICKUP_WAVE_LIFE, POPUP_NEAR_LIFT,
    SHIELD_BREAK_SHAKE, SHIELD_BREAK_WAVE_SCALE, SMASH_SHAKE,
};
use crate::data::Balance;
use crate::resources::{Game, PowerUps};
use crate::settings::Settings;
use crate::storage::save_best;
use crate::systems::feedback::Feedback;

pub(crate) fn check_collision(
    mut feedback: Feedback,
    mut clock: Clock,
    balance: Res<Balance>,
    mut power: ResMut<PowerUps>,
    mut game: ResMut<Game>,
    settings: Res<Settings>,
    player: Single<&Transform, With<Player>>,
    mut rocks: Query<(Entity, &Transform, &Sprite, &mut Rock)>,
) {
    if clock.is_frozen() {
        return;
    }
    let ship = player.translation.truncate();
    let rules = settings.rules();
    for (entity, transform, sprite, mut rock) in &mut rocks {
        let pos = transform.translation.truncate();
        let dist = pos.distance(ship);
        let reach = rock.radius + balance.player.radius;
        if dist < reach {
            if !rules.lethal || power.smash > 0.0 {
                let points = if !rules.scoring {
                    0
                } else {
                    balance.pickups.smash_points * power.multiplier(balance.combo.max_multiplier)
                };
                game.score += points;
                feedback.commands.entity(entity).despawn();
                feedback.shatter(
                    pos,
                    transform.rotation,
                    sprite.image.clone(),
                    sprite.custom_size.map(|v| v.x).unwrap_or(60.0),
                    Vec2::new(0.0, -rock.speed * 0.4),
                );
                feedback.shake(SMASH_SHAKE);
                feedback.play(Sound::Shatter);
                feedback.vibrate(balance.effects.vibrate_shatter_ms);
                if rules.scoring {
                    feedback.popup(format!("+{points}"), pos, COL_SMASH);
                }
                feedback.burst(pos, COL_SMASH, BURST_SHIELD_BREAK);
                continue;
            }
            if power.invuln > 0.0 {
                continue;
            }
            if power.shield > 0 {
                power.shield -= 1;
                power.invuln = balance.pickups.shield_invuln_secs;
                feedback.commands.entity(entity).despawn();
                feedback.shatter(
                    pos,
                    transform.rotation,
                    sprite.image.clone(),
                    sprite.custom_size.map(|v| v.x).unwrap_or(60.0),
                    Vec2::new(0.0, -rock.speed * 0.4),
                );
                feedback.shake(SHIELD_BREAK_SHAKE);
                feedback.play(Sound::ShieldBreak);
                feedback.play(Sound::Shatter);
                feedback.vibrate(balance.effects.vibrate_shatter_ms * 2);
                feedback.burst(pos, COL_NEAR, BURST_SHIELD_BREAK);
                feedback.wave(ship, COL_SHIELD, SHIELD_BREAK_WAVE_SCALE, PICKUP_WAVE_LIFE);
                continue;
            }
            if game.score > game.best {
                game.best = game.score;
                game.new_record = true;
                save_best(game.best);
            }
            game.ship_pos = ship;
            feedback.vibrate(balance.effects.vibrate_hit_ms);
            feedback.commands.entity(entity).insert(Hit);
            clock.freeze(&balance);
            return;
        }
        rock.min_dist = rock.min_dist.min(dist);
        if !rules.scoring || rock.passed || pos.y >= ship.y {
            continue;
        }
        rock.passed = true;
        if rock.min_dist >= reach + balance.effects.near_miss_margin {
            continue;
        }
        let combo = &balance.combo;
        power.combo = (power.combo + 1).min(combo.max_multiplier);
        power.combo_timer = combo.window_secs;
        let points = combo.near_miss_points * power.multiplier(combo.max_multiplier);
        game.score += points;
        feedback.play(Sound::Near);
        feedback.vibrate(balance.effects.vibrate_near_ms);
        feedback.popup(
            format!("+{points}"),
            ship + Vec2::new(0.0, POPUP_NEAR_LIFT),
            COL_NEAR,
        );
        feedback.spark_ring(ship, balance.effects.near_miss_sparks);
    }
}
