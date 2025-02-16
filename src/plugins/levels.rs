use crate::*;

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, display_level);
    }
}

fn display_level(mut commands: Commands) {
    // GROUND ENTITY
    commands.spawn((
        RigidBody::Static,
        Collider::rectangle(GROUND_DIM.x, GROUND_DIM.y),
        Sprite::from_color(Color::linear_rgb(0.0, 1.0, 0.0), GROUND_DIM),
        Transform::from_xyz(0.0, -200.0, 0.0),
    ));
}
