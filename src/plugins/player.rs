use crate::plugins::assets::GameAssets;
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
        app.add_systems(OnExit(AppState::Loading), init_player)
            .add_systems(Update, control_force.run_if(in_state(AppState::Running)));
    }
}
fn init_player(
    mut commands: Commands,
    mut effects: ResMut<Assets<EffectAsset>>,
    game_assets: Res<GameAssets>,
    image_assets: Res<Assets<Image>>,
) {
    let mut gradient = Gradient::new();
    gradient.add_key(0.0, Vec4::new(1., 0., 0., 1.));
    gradient.add_key(1.0, Vec4::ZERO);

    // Create a new expression module
    let mut module = Module::default();

    // On spawn, randomly initialize the position of the particle
    // to be over the surface of a sphere of radius 2 units.
    let init_pos = SetPositionSphereModifier {
        center: module.lit(Vec3::ZERO),
        radius: module.lit(1.),
        dimension: ShapeDimension::Surface,
    };

    // Also initialize a radial initial velocity to 6 units/sec
    // away from the (same) sphere center.
    let init_vel = SetVelocityTangentModifier {
        origin: module.lit(Vec3::ZERO),
        axis: module.lit(Vec3::NEG_Y),
        speed: module.lit(100.),
    };

    // Initialize the total lifetime of the particle, that is
    // the time for which it's simulated and rendered. This modifier
    // is almost always required, otherwise the particles will stay
    // alive forever, and new particles can't be spawned instead.
    let lifetime = module.lit(2.); // literal value "10.0"
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);

    // Every frame, add a gravity-like acceleration downward
    let accel = module.lit(Vec3::new(0., 0., 0.));
    let update_accel = AccelModifier::new(accel);

    let mut spawner = Spawner::rate(500.0.into());
    spawner.set_starts_active(false);
    // Create the effect asset
    let effect = EffectAsset::new(
        // Maximum number of particles alive at a time
        32768,   // Spawn at a rate of 5 particles per second
        spawner, // Move the expression module into the asset
        module,
    )
    .with_name("MyEffect")
    .init(init_pos)
    .init(init_vel)
    .init(init_lifetime)
    .update(update_accel)
    // Render the particles with a color gradient over their
    // lifetime. This maps the gradient key 0 to the particle spawn
    // time, and the gradient key 1 to the particle death (10s).
    .render(ColorOverLifetimeModifier { gradient });
    // Insert into the asset system
    let effect_asset = effects.add(effect);

    // PLAYER ENTITY

    let Some(sprite_handle) = game_assets.image_handles.get("rocket") else {
        return;
    };
    let sprite_image = image_assets.get(sprite_handle).unwrap();

    let collider = AbstractCollidersBuilder::try_from(sprite_image)
        .unwrap()
        .convex_polyline()
        .single()
        .and_then(AbstractCollider::to_avian)
        .unwrap();

    commands
        .spawn((
            Player,
            RigidBody::Dynamic,
            collider,
            // Collider::rectangle(PLAYER_DIM.x, PLAYER_DIM.y),
            // collider,
            // ColliderDensity(1.0),
            AngularDamping(5.0),
            CenterOfMass::new(COM_LOC.x, COM_LOC.y),
            // Sprite::from_color(Color::linear_rgb(1.0, 0.0, 0.0), PLAYER_DIM),
            Sprite {
                // image: asset_server.load("rocket.png"),
                image: sprite_handle.clone(),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.0),
            Mass(4000.0),
            ExternalForce::ZERO,
            DebugRender::default().with_collider_color(css::VIOLET.into()),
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

fn control_force(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut player: Query<(&mut ExternalForce, &Transform), With<Player>>,
    mut right_booster: Query<&mut Visibility, (With<RightBooster>, Without<Player>)>,
    mut left_booster: Query<
        &mut Visibility,
        (With<LeftBooster>, Without<Player>, Without<RightBooster>),
    >,
) {
    let mut right_vis = right_booster.single_mut();
    let mut left_vis = left_booster.single_mut();
    let (mut force, transform) = player.single_mut();

    let stable_force_offset = -100.0;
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
