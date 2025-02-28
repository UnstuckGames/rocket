use crate::*;

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_level_assets)
            .add_systems(OnExit(AppState::Loading), spawn_level);
    }
}

fn load_level_assets(asset_server: Res<AssetServer>, mut game_assets: ResMut<GameAssets>) {
    game_assets
        .image_handles
        // .insert("terrain", asset_server.load("test_level_bottom_multi.png"));
        .insert("terrain", asset_server.load("level_1.png"));
}

fn spawn_level(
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

    let colliders: Vec<Collider> = AbstractCollidersBuilder::try_from(sprite_image)
        .unwrap()
        .polyline()
        .multiple()
        // .single()
        .into_iter()
        .map(|collider| AbstractCollider::to_avian(collider).unwrap())
        .collect();

    commands
        .spawn((
            RigidBody::Static,
            Sprite {
                image: sprite_handle.clone(),
                ..default()
            },
            Transform::from_xyz(0.0, -200.0, 0.0),
            Restitution::new(0.5).with_combine_rule(CoefficientCombine::Average),
            Friction::new(0.05),
            StateScoped(AppState::Game),
        ))
        .with_children(|child| {
            colliders.iter().for_each(|collider| {
                child.spawn((collider.clone(), Transform::from_xyz(0., 0., 0.)));
            })
        });
}
