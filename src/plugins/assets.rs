use crate::*;

#[derive(Resource, Default)]
pub struct GameAssets {
    pub image_handles: HashMap<&'static str, Handle<Image>>,
}

pub struct AssetsPlugin;

impl Plugin for AssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameAssets::default())
            .init_state::<AppState>()
            .add_systems(Startup, load_assets)
            .add_systems(Update, check_assets.run_if(in_state(AppState::Loading)));
    }
}

fn load_assets(asset_server: Res<AssetServer>, mut game_assets: ResMut<GameAssets>) {
    game_assets.image_handles = HashMap::from([
        ("rocket", asset_server.load("rocket.png")),
        ("terrain", asset_server.load("terrain.png")),
    ]);
}

fn check_assets(
    asset_server: Res<AssetServer>,
    game_assets: Res<GameAssets>,
    mut state: ResMut<NextState<AppState>>,
) {
    let all_images_loaded = game_assets.image_handles.values().all(|handle| {
        asset_server
            .get_load_state(handle)
            .is_some_and(|state| matches!(state, LoadState::Loaded))
    });
    if all_images_loaded {
        println!("ASSETS LOADED!");
        state.set(AppState::Running);
    } else {
        println!("not loaded yet");
    }
}
