use bevy::color::Alpha;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::FontSize;

use crate::components::{
    BestText, ComboText, EffectBar, EffectIcon, EffectImage, PauseButton, PickupKind, ScorePop,
    ScoreText, ShieldCount,
};
use crate::config::{
    COL_GOLD, COL_MAGNET, COL_PANEL_SOFT, COL_SHIELD, COL_SLOW, COL_SMASH, COL_TEXT,
    COMBO_FADE_SECS, COMBO_MIN_ALPHA, POWER_WARN_BLINK_HZ, POWER_WARN_SECS, SCORE_POP_SCALE,
    SCORE_POP_SPEED,
};
use crate::data::{Balance, Strings};
use crate::loader::GameAssets;
use crate::resources::{Game, PowerUps};
use crate::settings::{Mode, Settings};
use crate::state::AppState;
use crate::ui::{button_node, button_with, shadow, text};

const TOP_BAR_HEIGHT: f32 = 12.0;
const SCORE_TEXT_BUDGET: f32 = 30.0;
const BEST_TEXT_BUDGET: f32 = 32.0;

fn fit_size(max_size: f32, budget: f32, chars: usize) -> f32 {
    (budget / chars.max(1) as f32).min(max_size)
}

#[cfg(target_arch = "wasm32")]
const TOP_BAR_OFFSET: f32 = 2.0;
#[cfg(not(target_arch = "wasm32"))]
const TOP_BAR_OFFSET: f32 = 7.0;
const ROW_BELOW_BAR: f32 = TOP_BAR_OFFSET + 8.0;

type ScoreQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextFont,
        &'static mut UiTransform,
        &'static mut ScorePop,
    ),
    (With<ScoreText>, Without<BestText>),
>;

type BestQuery<'w, 's> =
    Query<'w, 's, (&'static mut Text, &'static mut TextFont), (With<BestText>, Without<ScoreText>)>;

pub(crate) fn spawn_hud(
    mut commands: Commands,
    assets: Res<GameAssets>,
    strings: Res<Strings>,
    game: Res<Game>,
    settings: Res<Settings>,
) {
    spawn_top_bar(&mut commands, &assets, &strings, &game, settings.mode);
    spawn_combo_text(&mut commands, &assets);
    spawn_effect_icons(&mut commands, &assets);
}

fn hud_chip(min_width_vw: f32, align: JustifySelf) -> impl Bundle {
    (
        Node {
            height: Val::Vw(TOP_BAR_HEIGHT),
            min_width: Val::Vw(min_width_vw),
            padding: UiRect::horizontal(Val::Vw(3.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            justify_self: align,
            ..default()
        },
        BackgroundColor(COL_PANEL_SOFT),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.18)),
    )
}

fn spawn_top_bar(
    commands: &mut Commands,
    assets: &GameAssets,
    strings: &Strings,
    game: &Game,
    mode: Mode,
) {
    let scoring = mode.rules().scoring;
    let pause_node = Node {
        column_gap: Val::Vw(1.4),
        ..button_node(TOP_BAR_HEIGHT, TOP_BAR_HEIGHT)
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Percent(TOP_BAR_OFFSET),
                padding: UiRect::horizontal(Val::Percent(5.0)),
                display: Display::Grid,
                grid_template_columns: vec![
                    RepeatedGridTrack::flex(1, 1.0),
                    RepeatedGridTrack::auto(1),
                    RepeatedGridTrack::flex(1, 1.0),
                ],
                align_items: AlignItems::Center,
                ..default()
            },
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            row.spawn(hud_chip(16.0, JustifySelf::Start)).with_child((
                text(
                    &assets.font,
                    if scoring {
                        "0"
                    } else {
                        strings.mode_name(mode)
                    },
                    if scoring { 7.0 } else { 5.0 },
                    COL_TEXT,
                ),
                shadow(),
                ScoreText,
                ScorePop::default(),
                UiTransform::IDENTITY,
            ));
            row.spawn((button_with(pause_node, COL_PANEL_SOFT), PauseButton))
                .with_children(|button| {
                    for _ in 0..2 {
                        button.spawn((
                            Node {
                                width: Val::Vw(1.7),
                                height: Val::Vw(5.2),
                                border_radius: BorderRadius::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(COL_TEXT),
                        ));
                    }
                });
            if scoring {
                let best_label = format!("{}{}", strings.hud_best, game.best);
                row.spawn(hud_chip(0.0, JustifySelf::End)).with_child((
                    text(
                        &assets.font,
                        format!("{}{}", strings.hud_best, game.best),
                        fit_size(3.8, BEST_TEXT_BUDGET, best_label.chars().count()),
                        COL_GOLD,
                    ),
                    BestText,
                ));
            }
        });
}

fn spawn_combo_text(commands: &mut Commands, assets: &GameAssets) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(ROW_BELOW_BAR),
            right: Val::Percent(5.0),
            ..default()
        },
        Text::new(""),
        TextFont {
            font: assets.font.clone().into(),
            font_size: FontSize::Vw(6.0),
            ..default()
        },
        TextColor(COL_GOLD),
        ComboText,
        DespawnOnExit(AppState::Playing),
    ));
}

fn spawn_effect_icons(commands: &mut Commands, assets: &GameAssets) {
    let effects = [
        (PickupKind::Shield, COL_SHIELD),
        (PickupKind::Slow, COL_SLOW),
        (PickupKind::Magnet, COL_MAGNET),
        (PickupKind::Smash, COL_SMASH),
    ];
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(ROW_BELOW_BAR),
                left: Val::Percent(5.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Vw(2.0),
                ..default()
            },
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            for (kind, color) in effects {
                row.spawn((
                    Node {
                        display: Display::None,
                        flex_direction: FlexDirection::Column,
                        width: Val::Vw(9.0),
                        row_gap: Val::Px(3.0),
                        ..default()
                    },
                    EffectIcon(kind),
                ))
                .with_children(|icon| {
                    icon.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Vw(9.0),
                            ..default()
                        },
                        ImageNode::new(assets.pickup_image(kind).clone()),
                        EffectImage(kind),
                    ))
                    .with_children(|image| {
                        if kind == PickupKind::Shield {
                            image.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: Val::Px(-2.0),
                                    bottom: Val::Px(-4.0),
                                    ..default()
                                },
                                text(&assets.font, "", 3.6, COL_TEXT),
                                shadow(),
                                ShieldCount,
                            ));
                        }
                    });
                    icon.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(4.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.15)),
                    ))
                    .with_child((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(color),
                        EffectBar(kind),
                    ));
                });
            }
        });
}

pub(crate) fn update_hud(
    time: Res<Time>,
    strings: Res<Strings>,
    game: Res<Game>,
    settings: Res<Settings>,
    mut score: ScoreQuery,
    mut best: BestQuery,
) {
    if !settings.rules().scoring {
        return;
    }
    if let Ok((mut text, mut font, mut transform, mut pop)) = score.single_mut() {
        if game.score != pop.last || text.0.is_empty() {
            text.0 = game.score.to_string();
            pop.last = game.score;
            pop.t = 1.0;
            font.font_size = FontSize::Vw(fit_size(7.0, SCORE_TEXT_BUDGET, text.0.chars().count()));
        }
        if pop.t > 0.0 {
            pop.t = (pop.t - time.delta_secs() * SCORE_POP_SPEED).max(0.0);
            transform.scale = Vec2::splat(1.0 + SCORE_POP_SCALE * pop.t * pop.t);
        }
    }
    if let Ok((mut text, mut font)) = best.single_mut() {
        let label = format!("{}{}", strings.hud_best, game.best);
        font.font_size = FontSize::Vw(fit_size(3.8, BEST_TEXT_BUDGET, label.chars().count()));
        text.set_if_neq(Text::new(label));
    }
}

#[derive(SystemParam)]
pub(crate) struct EffectWidgets<'w, 's> {
    icons: Query<'w, 's, (&'static EffectIcon, &'static mut Node), Without<EffectBar>>,
    bars: Query<'w, 's, (&'static EffectBar, &'static mut Node), Without<EffectIcon>>,
    images: Query<'w, 's, (&'static EffectImage, &'static mut ImageNode)>,
    combo: Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<ComboText>>,
    count: Query<'w, 's, &'static mut Text, (With<ShieldCount>, Without<ComboText>)>,
}

pub(crate) fn update_effects(
    time: Res<Time>,
    power: Res<PowerUps>,
    settings: Res<Settings>,
    balance: Res<Balance>,
    mut widgets: EffectWidgets,
) {
    let remaining = |kind: PickupKind| match kind {
        PickupKind::Shield => power.shield as f32 / balance.pickups.shield_max.max(1) as f32,
        PickupKind::Slow => power.slow / balance.pickups.slow_secs.max(0.01),
        PickupKind::Magnet => power.magnet / balance.pickups.magnet_secs.max(0.01),
        PickupKind::Smash => power.smash / balance.pickups.smash_secs.max(0.01),
        PickupKind::Star => 0.0,
    };
    for (icon, node) in &mut widgets.icons {
        let display = if remaining(icon.0) > 0.0 {
            Display::Flex
        } else {
            Display::None
        };
        node.map_unchanged(|node| &mut node.display)
            .set_if_neq(display);
    }
    let seconds = |kind: PickupKind| match kind {
        PickupKind::Slow => power.slow,
        PickupKind::Magnet => power.magnet,
        PickupKind::Smash => power.smash,
        _ => f32::MAX,
    };
    let visible = (time.elapsed_secs() * POWER_WARN_BLINK_HZ).fract() < 0.5;
    for (image, mut node) in &mut widgets.images {
        let left = seconds(image.0);
        let alpha = if left > 0.0 && left <= POWER_WARN_SECS && !visible {
            0.0
        } else {
            1.0
        };
        node.color.set_alpha(alpha);
    }
    for (bar, node) in &mut widgets.bars {
        let width = Val::Percent(remaining(bar.0).clamp(0.0, 1.0) * 100.0);
        node.map_unchanged(|node| &mut node.width).set_if_neq(width);
    }
    if let Ok(mut text) = widgets.count.single_mut() {
        let label = if power.shield > 1 {
            format!("x{}", power.shield)
        } else {
            String::new()
        };
        text.set_if_neq(Text::new(label));
    }
    if let Ok((mut text, mut color)) = widgets.combo.single_mut() {
        let multiplier = power.multiplier(balance.combo.max_multiplier);
        let label = if multiplier > 1 && settings.rules().scoring {
            format!("x{multiplier}")
        } else {
            String::new()
        };
        text.set_if_neq(Text::new(label));
        let fade = (power.combo_timer / COMBO_FADE_SECS).clamp(COMBO_MIN_ALPHA, 1.0);
        color.set_if_neq(TextColor(COL_GOLD.with_alpha(fade)));
    }
}
