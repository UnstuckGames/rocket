use crate::plugins::assets::GameAssets;
use crate::*;

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(AppState::Loading), display_level);
    }
}

fn display_level(
    mut commands: Commands,
    game_assets: Res<GameAssets>,
    image_assets: Res<Assets<Image>>,
) {
    // GROUND ENTITY
    //
    let Some(sprite_handle) = game_assets.image_handles.get("terrain") else {
        return;
    };
    let sprite_image = image_assets.get(sprite_handle).unwrap();

    let collider = AbstractCollidersBuilder::try_from(sprite_image)
        .unwrap()
        .heightfield()
        .single()
        .and_then(AbstractCollider::to_avian)
        .unwrap();

    commands.spawn((
        RigidBody::Static,
        // Collider::rectangle(GROUND_DIM.x, GROUND_DIM.y),
        collider,
        // Sprite::from_color(Color::linear_rgb(0.0, 1.0, 0.0), GROUND_DIM),
        Sprite {
            image: sprite_handle.clone(),
            ..default()
        },
        Transform::from_xyz(0.0, -200.0, 0.0),
    ));
}
