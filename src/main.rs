use avian2d::prelude::*;
use bevy::{asset::LoadState, color::*, prelude::*};
use bevy_collider_gen::prelude::*;
use bevy_hanabi::prelude::*;
use std::collections::HashMap;

mod plugins;
use plugins::{DevPlugin, DiagnosticsPlugin, EffectsPlugin, LevelsPlugin, PlayerPlugin, UIPlugin};

mod elements;

// STATE, ASSET AND CAMERA MANAGEMENT ARE HANDLED IN THIS FILE!

const MARGIN: Val = Val::Px(12.);
const PLAYER_DIM: Vec2 = Vec2::new(25.0, 32.0);
const COM_LOC: Vec2 = Vec2::new(0.0, -20.0); // Center of mass location
const SET_FORCE: f32 = 5.0e6;
const STABLE_FORCE: f32 = 1.76e6;
const GRAVITY: f32 = 1.0e3;

// COLOR SCHEME
// #2b0f54
// #ab1f65
// #ff4f69
// #fff7f8
// #ff8142
// #ffda45
// #3368dc
// #49e7ec

#[derive(Clone, Copy)]
pub enum StateType {
    App(AppState),
    Game(GameState),
}

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum AppState {
    #[default]
    Splash,
    Loading,
    Game,
}

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, SubStates)]
#[source(AppState = AppState::Game)]
pub enum GameState {
    #[default]
    Running,
    Paused,
    Win,
    Lose,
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
        //
        // DEPENDENCY PLUGINS
        //
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Little Rocket Game".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            PhysicsPlugins::default().set(PhysicsInterpolationPlugin::interpolate_all()),
            HanabiPlugin,
            DevPlugin, // Only builds when the other_dev_tools feature is used
        ))
        //
        // STATE MANAGEMENT
        //
        .init_state::<AppState>()
        .add_sub_state::<GameState>()
        .enable_state_scoped_entities::<AppState>()
        .enable_state_scoped_entities::<GameState>()
        //
        // RESOURCE MANAGEMENT
        //
        .insert_resource(Gravity(Vec2::NEG_Y * GRAVITY))
        .insert_resource(GameAssets::default())
        .insert_resource(ClearColor(Srgba::hex("#ff4f69").unwrap().into()))
        //
        // MAIN SYSTEMS
        //
        .add_systems(Startup, spawn_camera)
        .add_systems(Update, check_assets.run_if(in_state(AppState::Loading)))
        .add_systems(OnEnter(GameState::Running), physics_on)
        .add_systems(OnExit(GameState::Running), physics_off)
        //
        // PLUGINS
        //
        .add_plugins((
            PlayerPlugin,
            // DiagnosticsPlugin,
            LevelsPlugin,
            EffectsPlugin,
            UIPlugin,
        ))
        .run();
}

fn check_assets(
    asset_server: Res<AssetServer>,
    game_assets: Res<GameAssets>,
    mut state: ResMut<NextState<AppState>>,
) {
    #[cfg(feature = "other_dev_tools")]
    println!("Loading!");
    let all_images_loaded = game_assets.image_handles.values().all(|handle| {
        asset_server
            .get_load_state(handle)
            .is_some_and(|state| matches!(state, LoadState::Loaded))
    });
    if all_images_loaded {
        #[cfg(feature = "other_dev_tools")]
        println!("ASSETS LOADED!");
        state.set(AppState::Game);
    } else {
        #[cfg(feature = "other_dev_tools")]
        println!("not loaded yet");
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((MainCamera, Transform::from_xyz(-1800.0, 1800.0, 0.0)));
}

fn physics_on(mut physics: ResMut<Time<Physics>>) {
    physics.unpause();
}

fn physics_off(mut physics: ResMut<Time<Physics>>) {
    physics.pause();
}
