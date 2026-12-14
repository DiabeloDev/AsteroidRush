use bevy::prelude::*;

use crate::components::{GuideButton, GuideClose, GuideOverlay, PickupKind};
use crate::config::{
    BUTTON_HEIGHT_SMALL, BUTTON_WIDTH, COL_BG, COL_GOLD, COL_GREEN, COL_TEXT, FONT_BUTTON,
    FONT_PANEL_TITLE,
};
use crate::data::Strings;
use crate::input::Pointer;
use crate::loader::GameAssets;
use crate::state::AppState;
use crate::ui::{button, card, fullscreen_column, shadow, text};

pub(super) fn spawn_guide(commands: &mut Commands, assets: &GameAssets, strings: &Strings) {
    let rows = [
        (PickupKind::Star, &strings.guide_star),
        (PickupKind::Shield, &strings.guide_shield),
        (PickupKind::Slow, &strings.guide_slow),
        (PickupKind::Magnet, &strings.guide_magnet),
        (PickupKind::Smash, &strings.guide_smash),
    ];
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                ..fullscreen_column()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.05, 0.7)),
            GlobalZIndex(10),
            GuideOverlay,
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|root| {
            root.spawn(card()).with_children(|panel| {
                panel.spawn((
                    text(
                        &assets.font,
                        strings.guide_title.clone(),
                        FONT_PANEL_TITLE,
                        COL_TEXT,
                    ),
                    shadow(),
                ));
                panel.spawn(text(
                    &assets.font,
                    strings.guide_controls.clone(),
                    3.4,
                    COL_GOLD,
                ));
                for (kind, label) in rows {
                    panel
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Vw(3.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Vw(10.0),
                                    height: Val::Vw(10.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                ImageNode::new(assets.pickup_image(kind).clone()),
                            ));
                            row.spawn((
                                Text::new(label.clone()),
                                TextFont {
                                    font: assets.font.clone().into(),
                                    font_size: bevy::text::FontSize::Vw(3.0),
                                    ..default()
                                },
                                TextColor(COL_TEXT),
                            ));
                        });
                }
                panel
                    .spawn((
                        button(BUTTON_WIDTH, BUTTON_HEIGHT_SMALL, COL_GREEN),
                        GuideClose,
                    ))
                    .with_child(text(
                        &assets.font,
                        strings.guide_close.clone(),
                        FONT_BUTTON,
                        COL_BG,
                    ));
            });
        });
}

pub(super) fn guide_input(
    mut commands: Commands,
    assets: Res<GameAssets>,
    strings: Res<Strings>,
    pointer: Pointer,
    open: Query<&Interaction, (With<GuideButton>, Changed<Interaction>)>,
    close: Query<&Interaction, (With<GuideClose>, Changed<Interaction>)>,
    overlay: Query<Entity, With<GuideOverlay>>,
) {
    if let Ok(entity) = overlay.single() {
        let closing = close.iter().any(|i| *i == Interaction::Pressed)
            || pointer.key_just_pressed(KeyCode::Escape);
        if closing {
            commands.entity(entity).despawn();
        }
    } else if open.iter().any(|i| *i == Interaction::Pressed) {
        spawn_guide(&mut commands, &assets, &strings);
    }
}
