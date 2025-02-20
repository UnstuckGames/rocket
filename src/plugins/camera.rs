use crate::plugins::player::Player;
use crate::*;

// COMPONENTS
#[derive(Component)]
#[require(Camera2d)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(AppState::Loading), init_camera)
            .add_systems(Update, move_camera);
    }
}

fn init_camera(mut commands: Commands) {
    commands.spawn(MainCamera);
}

fn move_camera(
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
    camera.translation = camera.translation.lerp(direction, time.delta_secs() * 2.0);
}
