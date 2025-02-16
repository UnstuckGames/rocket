use crate::*;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_effects)
            .add_systems(Update, control_effects);
    }
}

fn init_effects(mut commands: Commands) {}

fn control_effects(mut commands: Commands) {}
