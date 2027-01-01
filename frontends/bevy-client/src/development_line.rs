// THROWAWAY until the owner chooses the jump (spec 0184, 4.1 point 3; R13): the trial's toggles
// go then, and the charge is shown on the body's legs (4.2).
//! The development line: the session's word on the build, the character and its trial,
//! shown as it comes, top left; and the keys held, bottom left (spec 0184, 4.1 R13).

use bevy::prelude::*;

/// The text the development line is drawn in.
#[derive(Component)]
pub(crate) struct DevelopmentLine;

/// The text the keys held are drawn in.
#[derive(Component)]
struct HeldKeys;

/// Puts the development line on screen, empty until the session sends one, and the keys held.
pub(crate) struct DevelopmentLinePlugin;

impl Plugin for DevelopmentLinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, show_keys);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        DevelopmentLine,
        Text::new(""),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(8.0),
            ..default()
        },
    ));
    commands.spawn((
        HeldKeys,
        Text::new(held(&ButtonInput::default())),
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(8.0),
            left: Val::Px(8.0),
            ..default()
        },
    ));
}

// Every frame a key goes down or comes up: the keys held, named. Nothing is worded on a frame
// where no key changed.
fn show_keys(keys: Res<ButtonInput<KeyCode>>, mut text: Query<&mut Text, With<HeldKeys>>) {
    let changed =
        keys.get_just_pressed().next().is_some() || keys.get_just_released().next().is_some();
    if !changed {
        return;
    }
    for mut shown in &mut text {
        shown.0 = held(&keys);
    }
}

/// The keys held in `keys`, named plainly (`W`, `Up`, `Space`, `F5`) in alphabetical order.
fn held(keys: &ButtonInput<KeyCode>) -> String {
    let mut names: Vec<String> = keys.get_pressed().map(|key| name(*key)).collect();
    if names.is_empty() {
        return "Keys: none".to_owned();
    }
    names.sort();
    format!("Keys: {}", names.join(" "))
}

/// `key`'s name without Bevy's prefixes: `KeyW` is `W`, `ArrowUp` `Up`, `Digit1` `1`.
fn name(key: KeyCode) -> String {
    let debug = format!("{key:?}");
    ["Key", "Arrow", "Digit"]
        .iter()
        .find_map(|prefix| debug.strip_prefix(prefix))
        .map_or_else(|| debug.clone(), str::to_owned)
}

#[cfg(test)]
#[path = "development_line.tests.rs"]
mod tests;
