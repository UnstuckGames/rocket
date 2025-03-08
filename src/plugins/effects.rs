use crate::plugins::player::{Explosion, LeftBooster, RightBooster};
use crate::*;

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (init_boost, init_explosion))
            .add_systems(Update, control_boost.run_if(in_state(GameState::Running)))
            .add_systems(OnExit(GameState::Running), boost_off)
            .add_systems(OnEnter(GameState::Lose), explosion_on)
            .add_systems(OnExit(GameState::Lose), explosion_off)
            // ;;
            ;
    }
}

fn boost_off(
    mut right_boost: Query<&mut EffectInitializers, With<RightBooster>>,
    mut left_boost: Query<&mut EffectInitializers, (With<LeftBooster>, Without<RightBooster>)>,
) {
    let mut right_boost = right_boost.single_mut();
    let mut left_boost = left_boost.single_mut();

    left_boost.set_active(false);
    right_boost.set_active(false);
}

fn explosion_on(mut player: Query<&mut EffectInitializers, With<Explosion>>) {
    let mut explosion = player.single_mut();

    explosion.set_active(true);
}

fn explosion_off(mut player: Query<&mut EffectInitializers, With<Explosion>>) {
    let mut explosion = player.single_mut();

    explosion.set_active(false);
}

fn init_boost(mut effects: ResMut<Assets<EffectAsset>>, mut game_assets: ResMut<GameAssets>) {
    // BOOST PARTICLE
    let mut gradient = Gradient::new();
    gradient.add_key(0.0, Srgba::hex("#49e7ec").unwrap().to_vec4());
    gradient.add_key(1.0, Vec4::ZERO);

    let mut module = Module::default();

    let init_pos = SetPositionSphereModifier {
        center: module.lit(Vec3::ZERO),
        radius: module.lit(1.),
        dimension: ShapeDimension::Surface,
    };

    let init_vel = SetVelocityTangentModifier {
        origin: module.lit(Vec3::ZERO),
        axis: module.lit(Vec3::NEG_Y),
        speed: module.lit(200.),
    };

    let lifetime = module.lit(2.); // literal value "10.0"
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);

    let accel = module.lit(Vec3::new(0., 0., 0.));
    let update_accel = AccelModifier::new(accel);

    let mut spawner = Spawner::rate(1000.0.into());
    spawner.set_starts_active(false);
    let effect = EffectAsset::new(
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
    let effect_handle = effects.add(effect);

    game_assets
        .effects_handles
        .insert("boost_particle", effect_handle);
}

fn init_explosion(mut effects: ResMut<Assets<EffectAsset>>, mut game_assets: ResMut<GameAssets>) {
    // EXPLOSION PARTICLE
    let mut color_gradient1 = Gradient::new();
    color_gradient1.add_key(0.0, Vec4::new(4.0, 4.0, 4.0, 1.0));
    color_gradient1.add_key(0.1, Vec4::new(4.0, 4.0, 0.0, 1.0));
    color_gradient1.add_key(0.6, Vec4::new(4.0, 0.0, 0.0, 1.0));
    color_gradient1.add_key(1.0, Vec4::new(4.0, 0.0, 0.0, 0.0));

    let mut size_gradient1 = Gradient::new();
    size_gradient1.add_key(0.0, Vec3::splat(0.05));
    size_gradient1.add_key(0.3, Vec3::splat(0.05));
    size_gradient1.add_key(1.0, Vec3::splat(0.0));

    let writer = ExprWriter::new();

    // Give a bit of variation by randomizing the age per particle. This will
    // control the starting color and starting size of particles.
    let age = writer.lit(0.).uniform(writer.lit(0.2)).expr();
    let init_age = SetAttributeModifier::new(Attribute::AGE, age);

    // Give a bit of variation by randomizing the lifetime per particle
    let lifetime = writer.lit(0.8).normal(writer.lit(1.2)).expr();
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);

    // Add constant downward acceleration to simulate gravity
    let accel = writer.lit(Vec3::Y * -16.).expr();
    let update_accel = AccelModifier::new(accel);

    // Add drag to make particles slow down a bit after the initial explosion
    let drag = writer.lit(4.).expr();
    let update_drag = LinearDragModifier::new(drag);

    let init_pos = SetPositionSphereModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        radius: writer.lit(0.1).expr(),
        dimension: ShapeDimension::Volume,
    };

    // Give a bit of variation by randomizing the initial speed
    let init_vel = SetVelocitySphereModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        speed: (writer.rand(ScalarType::Float) * writer.lit(20.) + writer.lit(60.)).expr(),
    };

    // Clear the trail velocity so trail particles just stay in place as they fade
    // away
    let init_vel_trail =
        SetAttributeModifier::new(Attribute::VELOCITY, writer.lit(Vec3::ZERO).expr());

    let lead = ParticleGroupSet::single(0);
    let trail = ParticleGroupSet::single(1);

    let mut spawner = Spawner::burst(2048.0.into(), 2.0.into());
    spawner.set_starts_active(false);

    let effect = EffectAsset::new(
        // 2k lead particles, with 32 trail particles each
        2048,
        spawner,
        writer.finish(),
    )
    // Tie together trail particles to make arcs. This way we don't need a lot of them, yet there's
    // a continuity between them.
    .with_ribbons(2048 * 32, 1.0 / 64.0, 0.2, 0)
    .with_name("explosion")
    .init_groups(init_pos, lead)
    .init_groups(init_vel, lead)
    .init_groups(init_age, lead)
    .init_groups(init_lifetime, lead)
    .init_groups(init_vel_trail, trail)
    .update_groups(update_drag, lead)
    .update_groups(update_accel, lead)
    .render_groups(
        ColorOverLifetimeModifier {
            gradient: color_gradient1.clone(),
        },
        lead,
    )
    .render_groups(
        SizeOverLifetimeModifier {
            gradient: size_gradient1.clone(),
            screen_space_size: false,
        },
        lead,
    )
    .render_groups(
        ColorOverLifetimeModifier {
            gradient: color_gradient1,
        },
        trail,
    )
    .render_groups(
        SizeOverLifetimeModifier {
            gradient: size_gradient1,
            screen_space_size: false,
        },
        trail,
    );

    let effect_handle = effects.add(effect);
    game_assets
        .effects_handles
        .insert("explosion_particle", effect_handle);
}

fn control_boost(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut right_boost: Query<&mut EffectInitializers, With<RightBooster>>,
    mut left_boost: Query<&mut EffectInitializers, (With<LeftBooster>, Without<RightBooster>)>,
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
