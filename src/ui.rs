use bevy::color::{Alpha, Mix};
use bevy::prelude::*;
use bevy::text::FontSize;

use crate::components::UiButton;
use crate::config::COL_PANEL_SOFT;

pub(crate) fn text(
    font: &Handle<Font>,
    s: impl Into<String>,
    vw: f32,
    color: Color,
) -> impl Bundle {
    (
        Text::new(s.into()),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Vw(vw),
            ..default()
        },
        TextColor(color),
        TextLayout::justify(Justify::Center),
    )
}

pub(crate) fn fullscreen_column() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::Percent(3.0),
        ..default()
    }
}

pub(crate) const PANEL_BG: Color = Color::srgba(0.03, 0.05, 0.12, 0.9);
pub(crate) const PANEL_BORDER: Color = Color::srgba(0.45, 0.75, 1.0, 0.45);

pub(crate) fn chip() -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(Val::Vw(3.0), Val::Vw(1.5)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(COL_PANEL_SOFT),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.18)),
    )
}

pub(crate) fn card() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Vw(4.0),
            padding: UiRect::all(Val::Vw(7.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            ..default()
        },
        BackgroundColor(PANEL_BG),
        BorderColor::all(PANEL_BORDER),
    )
}

pub(crate) fn button_node(width_vw: f32, height_vw: f32) -> Node {
    Node {
        width: Val::Vw(width_vw),
        height: Val::Vw(height_vw),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Px(12.0)),
        ..default()
    }
}

pub(crate) fn button_with(node: Node, base: Color) -> impl Bundle {
    (
        Button,
        node,
        BackgroundColor(base),
        BorderColor::all(base.mix(&Color::WHITE, 0.4).with_alpha(0.8)),
        UiTransform::IDENTITY,
        UiButton { base },
    )
}

pub(crate) fn button(width_vw: f32, height_vw: f32, base: Color) -> impl Bundle {
    button_with(button_node(width_vw, height_vw), base)
}

pub(crate) fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(3.0, 3.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.55),
    }
}
