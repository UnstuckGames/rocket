use crate::*;

use crate::plugins::player::{LeftBooster, RightBooster};

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_effects)
            .add_systems(Update, control_effects);
    }
}

fn init_effects(mut commands: Commands, mut effects: ResMut<Assets<EffectAsset>>) {
    // let mut gradient = Gradient::new();
    // gradient.add_key(0.0, Vec4::new(1., 0., 0., 1.));
    // gradient.add_key(1.0, Vec4::ZERO);
    //
    // // Create a new expression module
    // let mut module = Module::default();
    //
    // // On spawn, randomly initialize the position of the particle
    // // to be over the surface of a sphere of radius 2 units.
    // let init_pos = SetPositionSphereModifier {
    //     center: module.lit(Vec3::ZERO),
    //     radius: module.lit(1.),
    //     dimension: ShapeDimension::Surface,
    // };
    //
    // // Also initialize a radial initial velocity to 6 units/sec
    // // away from the (same) sphere center.
    // let init_vel = SetVelocityTangentModifier {
    //     origin: module.lit(Vec3::ZERO),
    //     axis: module.lit(Vec3::NEG_Y),
    //     speed: module.lit(100.),
    // };
    //
    // // Initialize the total lifetime of the particle, that is
    // // the time for which it's simulated and rendered. This modifier
    // // is almost always required, otherwise the particles will stay
    // // alive forever, and new particles can't be spawned instead.
    // let lifetime = module.lit(2.); // literal value "10.0"
    // let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, lifetime);
    //
    // // Every frame, add a gravity-like acceleration downward
    // let accel = module.lit(Vec3::new(0., 0., 0.));
    // let update_accel = AccelModifier::new(accel);
    //
    // // Create the effect asset
    // let effect = EffectAsset::new(
    //     // Maximum number of particles alive at a time
    //     32768,
    //     // Spawn at a rate of 5 particles per second
    //     Spawner::rate(500.0.into()),
    //     // Move the expression module into the asset
    //     module,
    // )
    // .with_name("MyEffect")
    // .with_simulation_condition(SimulationCondition::WhenVisible)
    // .init(init_pos)
    // .init(init_vel)
    // .init(init_lifetime)
    // .update(update_accel)
    // // Render the particles with a color gradient over their
    // // lifetime. This maps the gradient key 0 to the particle spawn
    // // time, and the gradient key 1 to the particle death (10s).
    // .render(ColorOverLifetimeModifier { gradient });
    //
    // // Insert into the asset system
    // let effect_asset = effects.add(effect);
}

fn control_effects(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut right_boost: Query<&mut EffectInitializers, (With<ParticleEffect>, With<RightBooster>)>,
    mut left_boost: Query<
        &mut EffectInitializers,
        (
            With<ParticleEffect>,
            With<LeftBooster>,
            Without<RightBooster>,
        ),
    >,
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
