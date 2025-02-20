use avian2d::prelude::*;
use bevy::{asset::LoadState, color::palettes::css, prelude::*};
use bevy_collider_gen::prelude::*;
use bevy_hanabi::prelude::*;
use bevy_prototype_lyon::{prelude::*, shapes};
use std::collections::HashMap;

mod plugins;
use plugins::{
    AssetsPlugin, CameraPlugin, DiagnosticsPlugin, EffectsPlugin, LevelsPlugin, PlayerPlugin,
};

const MARGIN: Val = Val::Px(12.);

const PLAYER_DIM: Vec2 = Vec2::new(50.0, 80.0);
const GROUND_DIM: Vec2 = Vec2::new(1000.0, 80.0);
const COM_LOC: Vec2 = Vec2::new(0.0, -40.0); // Center of mass location
const SET_FORCE: f32 = 5.0e6;
const STABLE_FORCE: f32 = 1.76e6;
const GRAVITY: f32 = 1.0e3;

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Running,
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bevy Workshop".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            PhysicsPlugins::default(),
            HanabiPlugin,
            PhysicsDebugPlugin::default(),
            ShapePlugin,
        ))
        .insert_resource(Gravity(Vec2::NEG_Y * GRAVITY))
        .add_plugins((
            PlayerPlugin,
            DiagnosticsPlugin,
            LevelsPlugin,
            CameraPlugin,
            EffectsPlugin,
            AssetsPlugin,
        ))
        .run();
}
