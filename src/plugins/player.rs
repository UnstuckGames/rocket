use crate::*;

// COMPONENTS
#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct RightBooster;

#[derive(Component)]
pub struct LeftBooster;

// PLUGIN
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_player_assets)
            .add_systems(OnExit(GameState::Loading), spawn_player)
            .add_systems(
                Update,
                (control_player, print_collisions).run_if(in_state(GameState::Running)),
            )
            .add_systems(
                PostUpdate,
                move_camera_with_player
                    .before(TransformSystem::TransformPropagate)
                    .run_if(in_state(GameState::Running)),
            );
    }
}

fn load_player_assets(asset_server: Res<AssetServer>, mut game_assets: ResMut<GameAssets>) {
    game_assets
        .image_handles
        .insert("rocket", asset_server.load("rocket_test.png"));
}

fn spawn_player(
    mut commands: Commands,
    game_assets: Res<GameAssets>,
    image_assets: Res<Assets<Image>>,
) {
    // PLAYER ENTITY

    let Some(sprite_handle) = game_assets.image_handles.get("rocket") else {
        return;
    };
    let sprite_image = image_assets.get(sprite_handle).unwrap();

    let collider = AbstractCollidersBuilder::try_from(sprite_image)
        .unwrap()
        .convex_hull()
        .single()
        .and_then(AbstractCollider::to_avian)
        .unwrap();

    let Some(effect_asset) = game_assets.effects_handles.get("boost_particle") else {
        return;
    };

    commands
        .spawn((
            Player,
            RigidBody::Dynamic,
            // collider,
            Collider::capsule(12.5, 10.),
            AngularDamping(12.0),
            CenterOfMass::new(COM_LOC.x, COM_LOC.y),
            Restitution::new(0.5).with_combine_rule(CoefficientCombine::Average),
            Friction::new(0.05),
            Sprite {
                image: sprite_handle.clone(),
                ..default()
            },
            Transform::from_xyz(-1800.0, 1600.0, 0.0),
            Mass(4000.0),
            ExternalForce::ZERO,
            // DebugRender::default().with_collider_color(css::VIOLET.into()),
        ))
        .with_children(|parent| {
            // Right booster
            parent.spawn((
                // Transform::from_xyz(PLAYER_DIM.x / 2.0, -1.0 * PLAYER_DIM.y / 2.0, 0.0),
                // Visibility::Hidden,
                ParticleEffectBundle {
                    effect: ParticleEffect::new(effect_asset.clone()),
                    transform: Transform::from_xyz(
                        PLAYER_DIM.x / 2.0,
                        -1.0 * PLAYER_DIM.y / 2.0,
                        0.0,
                    ),

                    ..Default::default()
                },
                RightBooster,
            ));

            // Left booster
            parent.spawn((
                ParticleEffectBundle {
                    effect: ParticleEffect::new(effect_asset.clone()),
                    transform: Transform::from_xyz(
                        -1.0 * PLAYER_DIM.x / 2.0,
                        -1.0 * PLAYER_DIM.y / 2.0,
                        0.0,
                    ),
                    ..Default::default()
                },
                LeftBooster,
            ));
        });
}

fn control_player(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&mut ExternalForce, &Transform), With<Player>>,
) {
    let (mut force, transform) = player.single_mut();

    let stable_force_offset = -50.0;
    let angle = transform.rotation.to_euler(EulerRot::XYZ).2; // Rotation angle of the local
                                                              // coordinate system of the
                                                              // player
    let local_x = Vec2::from_angle(angle); // Vector pointing in the direction of the local
                                           // x-axis of the player reference frame.
    let pointing_vector = local_x.rotate(Vec2::Y); // Vector pointing in the direction of the
                                                   // local y-axis of the player reference
                                                   // frame. Points along the rocket.
                                                   //

    let force_vector = pointing_vector * SET_FORCE;
    // Turning the transform.translation Vec3 into a Vec2 for convenience.
    let location = Vec2::new(transform.translation.x, transform.translation.y);

    // center_of_mass and force_points are in world space
    let center_of_mass = location + local_x.rotate(COM_LOC);

    let mut force_to_apply = ExternalForce::ZERO;
    force_to_apply.apply_force_at_point(
        Vec2::NEG_Y * STABLE_FORCE,
        center_of_mass + pointing_vector * stable_force_offset,
        center_of_mass,
    );

    // Left Booster
    if keyboard_input.pressed(KeyCode::KeyA) {
        let force_loc = location
            + local_x.rotate(Vec2::new(
                -1.0 * PLAYER_DIM.x / 2.0,
                -1.0 * PLAYER_DIM.y / 2.0,
            ));
        force_to_apply.apply_force_at_point(force_vector, force_loc, center_of_mass);
    }
    // Right Booster
    if keyboard_input.pressed(KeyCode::KeyD) {
        let force_loc = location
            + local_x.rotate(Vec2::new(
                1.0 * PLAYER_DIM.x / 2.0,
                -1.0 * PLAYER_DIM.y / 2.0,
            ));
        force_to_apply.apply_force_at_point(force_vector, force_loc, center_of_mass);
    }

    *force = force_to_apply;
}

fn move_camera_with_player(
    mut camera: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
    player: Query<&Transform, (With<Player>, Without<Camera2d>)>,
    time: Res<Time>,
) {
    let Ok(mut camera) = camera.get_single_mut() else {
        return;
    };
    let Ok(player) = player.get_single() else {
        return;
    };

    let Vec3 { x, y, .. } = player.translation;
    let direction = Vec3::new(x, y, camera.translation.z);
    camera.translation = camera.translation.lerp(direction, time.delta_secs() * 10.0);
}

fn print_collisions(mut collision_event_reader: EventReader<Collision>) {
    for Collision(contacts) in collision_event_reader.read() {
        if contacts.total_normal_impulse > 50_000. {
            println!(
                "Entities {} and {} are colliding with impulse {}.",
                contacts.entity1, contacts.entity2, contacts.total_normal_impulse
            )
        };
    }
}
