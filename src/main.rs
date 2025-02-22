use avian2d::prelude::*;
use bevy::{asset::LoadState, prelude::*};
use bevy_collider_gen::prelude::*;
use bevy_hanabi::prelude::*;
use bevy_prototype_lyon::prelude::*;
use std::collections::HashMap;

mod plugins;
use plugins::{DiagnosticsPlugin, EffectsPlugin, LevelsPlugin, PlayerPlugin};

// STATE, ASSET AND CAMERA MANAGEMENT ARE HANDLED IN THIS FILE!

const MARGIN: Val = Val::Px(12.);
const PLAYER_DIM: Vec2 = Vec2::new(50.0, 80.0);
const COM_LOC: Vec2 = Vec2::new(0.0, -40.0); // Center of mass location
const SET_FORCE: f32 = 5.0e6;
const STABLE_FORCE: f32 = 1.76e6;
const GRAVITY: f32 = 1.0e3;

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    Loading,
    Running,
}

#[derive(Resource, Default)]
pub struct GameAssets {
    pub image_handles: HashMap<&'static str, Handle<Image>>,
    pub effects_handles: HashMap<&'static str, Handle<EffectAsset>>,
}

#[derive(Component)]
#[require(Camera2d)]
struct MainCamera;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Rocket".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            PhysicsPlugins::default(),
            HanabiPlugin,
            // PhysicsDebugPlugin::default(),
            ShapePlugin,
        ))
        .init_state::<GameState>()
        .insert_resource(Gravity(Vec2::NEG_Y * GRAVITY))
        .insert_resource(GameAssets::default())
        .add_systems(Update, check_assets.run_if(in_state(GameState::Loading)))
        .add_systems(OnExit(GameState::Loading), spawn_camera)
        .add_plugins((PlayerPlugin, DiagnosticsPlugin, LevelsPlugin, EffectsPlugin))
        .run();
}

fn check_assets(
    asset_server: Res<AssetServer>,
    game_assets: Res<GameAssets>,
    mut state: ResMut<NextState<GameState>>,
) {
    let all_images_loaded = game_assets.image_handles.values().all(|handle| {
        asset_server
            .get_load_state(handle)
            .is_some_and(|state| matches!(state, LoadState::Loaded))
    });
    if all_images_loaded {
        println!("ASSETS LOADED!");
        state.set(GameState::Running);
    } else {
        println!("not loaded yet");
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(MainCamera);
}
