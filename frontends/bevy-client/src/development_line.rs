// THROWAWAY until the owner chooses the jump (spec 0184, 4.1 point 3; R13): the trial's toggles
// go then, and the charge is shown on the body's legs (4.2).
//! The development line: the session's word on the trial, shown as it comes, top left.

use bevy::prelude::*;

/// The text the development line is drawn in.
#[derive(Component)]
pub(crate) struct DevelopmentLine;

/// Puts the development line on screen, empty until the session sends one.
pub(crate) struct DevelopmentLinePlugin;

impl Plugin for DevelopmentLinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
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
}

#[cfg(test)]
#[path = "development_line.tests.rs"]
mod tests;
