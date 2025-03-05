use crate::plugins::{player::Player, ui::HUD};
use crate::*;
use avian2d::math::PI;

// COMPONENTS
#[derive(Component)]
struct PlayerText;

#[derive(Component)]
struct ForceText;

// PLUGIN
pub struct DiagnosticsPlugin;

impl Plugin for DiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Game), spawn_diagnostics)
            .add_systems(Update, run_diagnostics.run_if(in_state(AppState::Game)));
    }
}

fn spawn_diagnostics(mut commands: Commands, hud: Res<HUD>) {
    commands.entity(hud.hud).with_children(|parent| {
        // Player diagnostic
        parent.spawn((
            Text::new(""),
            TextFont {
                font_size: 12.0,
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Left),
            PlayerText,
        ));
        // Force diagnostic
        parent.spawn((
            Text::new(""),
            TextFont {
                font_size: 12.0,
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Left),
            ForceText,
        ));
    });
}

fn run_diagnostics(
    player: Query<
        (
            &LinearVelocity,
            &AngularVelocity,
            &Transform,
            &ComputedMass,
            &ExternalForce,
        ),
        With<Player>,
    >,
    mut player_text: Query<&mut Text, With<PlayerText>>,
    mut force_text: Query<&mut Text, (With<ForceText>, Without<PlayerText>)>,
) {
    if let Ok((lin_velocity, ang_velocity, transform, mass, force)) = player.get_single() {
        for mut text in player_text.iter_mut() {
            text.0 = format!(
                "Linear Velocity: ({v_x:.2}, {v_y:.2})\nAngular Velocity Velocity: {w_z:.2}\nPosition: ({x}, {y})\nAngle: {angle}\nMass: {m}:",
                v_x = lin_velocity.x,
                v_y = lin_velocity.y,
                w_z = ang_velocity.0,
                x = transform.translation.x,
                y = transform.translation.y,
                angle = transform.rotation.to_euler(EulerRot::XYZ).2 * 180.0/PI,
                m = mass.value(),
            );
        }

        for mut text in force_text.iter_mut() {
            text.0 = format!(
                "Force: ({f_x}, {f_y})\nTorqe: {t_z}",
                f_x = force.x,
                f_y = force.y,
                t_z = force.torque()
            );
        }
    }
}

fn print_resources(world: &World) {
    let components = world.components();

    let mut r: Vec<_> = world
        .storages()
        .resources
        .iter()
        .map(|(id, _)| components.get_info(id).unwrap())
        .map(|info| info.name())
        .collect();

    // sort list alphebetically
    r.sort();
    r.iter().for_each(|name| println!("{}", name));
}
