use crate::plugins::player::Player;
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
        app.add_systems(OnExit(AppState::Loading), init_diagnostics)
            .add_systems(Update, run_diagnostics.run_if(in_state(AppState::Game)));
    }
}

fn init_diagnostics(mut commands: Commands) {
    // UI
    // Top node fills screen
    // May want to move this parent node to the UI plugin file
    commands
        .spawn((Node {
            // fill the entire window
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Start,
            padding: UiRect::all(MARGIN),
            row_gap: MARGIN,
            ..Default::default()
        },))
        .with_children(|parent| {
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
