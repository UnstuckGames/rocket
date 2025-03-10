use crate::plugins::levels::WinID;
use crate::*;

// COMPONENTS
#[derive(Component)]
pub struct Player;

#[derive(Resource)]
pub struct PlayerID {
    pub player: Entity,
}

#[derive(Component)]
pub struct RightBooster;

#[derive(Component)]
pub struct LeftBooster;

#[derive(Component)]
pub struct Explosion;

#[derive(Component)]
struct PreviousVelocity(LinearVelocity);

#[derive(Component)]
pub struct Health(pub f32);

// PLUGIN
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_player_assets)
            .add_systems(OnExit(AppState::Loading), spawn_player)
            .add_systems(
                Update,
                (control_player, handle_damage)
                    .chain()
                    .run_if(in_state(AppState::Game)),
            )
            .add_systems(Update, check_win.run_if(in_state(GameState::Running)))
            .add_systems(
                PostUpdate,
                move_camera_with_player
                    .before(TransformSystem::TransformPropagate)
                    .run_if(in_state(AppState::Game)),
            );
    }
}

fn load_player_assets(asset_server: Res<AssetServer>, mut game_assets: ResMut<GameAssets>) {
    game_assets
        .image_handles
        .insert("rocket", asset_server.load("rocket_test.png"));
}

fn spawn_player(mut commands: Commands, game_assets: Res<GameAssets>) {
    // PLAYER ENTITY

    let Some(sprite_handle) = game_assets.image_handles.get("rocket") else {
        return;
    };

    let Some(boost_effect) = game_assets.effects_handles.get("boost_particle") else {
        return;
    };

    let Some(explosion_effect) = game_assets.effects_handles.get("explosion_particle") else {
        return;
    };

    let player = commands
        .spawn((
            Player,
            RigidBody::Dynamic,
            Collider::capsule(12.5, 10.),
            AngularDamping(12.0),
            CenterOfMass::new(COM_LOC.x, COM_LOC.y),
            Restitution::new(0.5).with_combine_rule(CoefficientCombine::Average),
            Friction::new(0.05),
            PreviousVelocity(LinearVelocity::ZERO),
            Health(100.0),
            Sprite {
                image: sprite_handle.clone(),
                ..default()
            },
            Transform::from_xyz(-1800.0, 1800.0, 0.0),
            Mass(4000.0),
            ExternalForce::ZERO,
            StateScoped(AppState::Game),
        ))
        .with_children(|parent| {
            // Right booster
            parent.spawn((
                ParticleEffectBundle {
                    effect: ParticleEffect::new(boost_effect.clone()),
                    transform: Transform::from_xyz(
                        PLAYER_DIM.x / 2.0,
                        -1.0 * PLAYER_DIM.y / 2.0,
                        0.0,
                    ),

                    ..default()
                },
                RightBooster,
            ));

            // Left booster
            parent.spawn((
                ParticleEffectBundle {
                    effect: ParticleEffect::new(boost_effect.clone()),
                    transform: Transform::from_xyz(
                        -1.0 * PLAYER_DIM.x / 2.0,
                        -1.0 * PLAYER_DIM.y / 2.0,
                        0.0,
                    ),
                    ..default()
                },
                LeftBooster,
            ));

            // Explosion
            parent.spawn((
                Explosion,
                ParticleEffectBundle {
                    effect: ParticleEffect::new(explosion_effect.clone()),
                    ..default()
                },
            ));
        })
        .id();

    commands.insert_resource(PlayerID { player });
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

fn handle_damage(
    mut player: Query<(&mut PreviousVelocity, &LinearVelocity, &mut Health), With<Player>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let (mut prev_velocity, curr_velocity, mut health) = player.single_mut();

    let delta_v = (prev_velocity.0.as_dvec2() - curr_velocity.as_dvec2()).length() as f32;

    if delta_v > 300.0 {
        health.0 = (health.0 - delta_v / 300.0).clamp(0.0, 100.0);

        #[cfg(feature = "other_dev_tools")]
        println!("Delta V: {:?}", delta_v);
        #[cfg(feature = "other_dev_tools")]
        println!("Health: {}", health.0);
    };
    if keyboard_input.just_pressed(KeyCode::KeyJ) {
        health.0 = 0.0;
    }
    prev_velocity.0 = *curr_velocity;
}

fn check_win(
    mut collision_event_reader: EventReader<Collision>,
    player: Res<PlayerID>,
    win: Res<WinID>,
    mut game_state: ResMut<NextState<GameState>>,
    velocity_query: Query<&LinearVelocity, With<Player>>,
) {
    for Collision(contacts) in collision_event_reader.read() {
        if ((contacts.entity1 == player.player) & (contacts.entity2 == win.win))
            | ((contacts.entity2 == player.player) & (contacts.entity1 == win.win))
        {
            #[cfg(feature = "other_dev_tools")]
            println!(
                "Entities {} and {} are colliding",
                contacts.entity1, contacts.entity2,
            );

            let velocity = velocity_query.single();
            #[cfg(feature = "other_dev_tools")]
            println!("Speed: {}", velocity.0.length());
            if velocity.0.length() <= 1. {
                game_state.set(GameState::Win);
            }
        }
    }
}
