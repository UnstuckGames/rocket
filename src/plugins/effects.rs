use crate::*;

use crate::plugins::player::{LeftBooster, RightBooster};

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_effects) // maybe need to change to OnExit
            .add_systems(Update, control_effects);
    }
}

fn init_effects(mut commands: Commands, mut effects: ResMut<Assets<EffectAsset>>) {}

fn control_effects(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut right_boost: Query<&mut EffectInitializers, (With<ParticleEffect>, With<RightBooster>)>,
    mut left_boost: Query<
        &mut EffectInitializers,
        (
            With<ParticleEffect>,
            With<LeftBooster>,
            Without<RightBooster>,
        ),
    >,
) {
    if let Ok(mut right_spawn) = right_boost.get_single_mut() {
        if keyboard_input.just_pressed(KeyCode::KeyD) {
            right_spawn.set_active(true);
        }
        if keyboard_input.just_released(KeyCode::KeyD) {
            right_spawn.set_active(false);
        }
    };
    if let Ok(mut left_spawn) = left_boost.get_single_mut() {
        if keyboard_input.just_pressed(KeyCode::KeyA) {
            left_spawn.set_active(true);
        }
        if keyboard_input.just_released(KeyCode::KeyA) {
            left_spawn.set_active(false);
        }
    };
}
