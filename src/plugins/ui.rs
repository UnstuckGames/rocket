use crate::*;

pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Running), spawn_hud)
            .add_systems(Update, update_hud.run_if(in_state(GameState::Running)));
    }
}

fn spawn_hud() {}
fn update_hud() {}
