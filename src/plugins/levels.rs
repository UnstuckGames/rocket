use crate::*;

#[derive(Component)]
pub struct Win;

#[derive(Resource)]
pub struct WinID {
    pub win: Entity,
}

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
        .insert("terrain", asset_server.load("level_1.png"));
    game_assets
        .image_handles
        .insert("win_zone", asset_server.load("level_1_win.png"));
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

    let Some(win_handle) = game_assets.image_handles.get("win_zone") else {
        return;
    };

    let win_image = image_assets.get(win_handle).unwrap();

    let win_collider = AbstractCollidersBuilder::try_from(win_image)
        .unwrap()
        .polyline()
        .single()
        .and_then(AbstractCollider::to_avian)
        .unwrap();

    // MAIN COLLIDERS
    commands
        .spawn((
            RigidBody::Static,
            Sprite {
                image: sprite_handle.clone(),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.0),
            Restitution::new(0.5).with_combine_rule(CoefficientCombine::Average),
            Friction::new(0.05),
            StateScoped(AppState::Game),
        ))
        .with_children(|child| {
            colliders.iter().for_each(|collider| {
                child.spawn((collider.clone(), Transform::from_xyz(0., 0., 0.)));
            })
        });

    // WIN ZONE!!
    let win = commands
        .spawn((
            RigidBody::Static,
            Win,
            Sensor,
            // Sprite {
            //     image: win_handle.clone(),
            //     ..default()
            // },
            win_collider,
            CollidingEntities::default(),
            StateScoped(AppState::Game),
        ))
        .id();

    commands.insert_resource(WinID { win });
}
