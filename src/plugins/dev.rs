use crate::*;

pub struct DevPlugin;

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "other_dev_tools")]
        app.add_plugins((PhysicsDebugPlugin::default(), DiagnosticsPlugin));
    }
}
