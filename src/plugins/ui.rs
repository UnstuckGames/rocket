use crate::elements::{button::*, menu::*};
use crate::*;

use crate::plugins::player::{Health, Player};

#[derive(Component)]
pub struct HealthBar;

#[derive(Resource)]
pub struct HUD {
    pub hud: Entity,
}

pub struct UIPlugin;
impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app
            //
            // HUD
            //
            .add_systems(OnExit(AppState::Loading), spawn_hud)
            .add_systems(Update, (update_hud).run_if(in_state(AppState::Game)))
            //
            // SPLASH
            //
            .add_systems(OnEnter(AppState::Splash), spawn_splash_screen)
            .add_systems(Update, query_buttons.run_if(in_state(AppState::Splash)))
            //
            // PAUSE
            //
            .add_systems(Update, toggle_pause_menu.run_if(in_state(AppState::Game)))
            .add_systems(OnEnter(GameState::Paused), spawn_pause_menu)
            .add_systems(Update, query_buttons.run_if(in_state(GameState::Paused)))
            //
            // WIN
            //
            .add_systems(OnEnter(GameState::Win), spawn_win_menu)
            .add_systems(Update, query_buttons.run_if(in_state(GameState::Win)))
            //
            // LOSE
            //
            .add_systems(PostUpdate, check_lose.run_if(in_state(GameState::Running)))
            .add_systems(OnEnter(GameState::Lose), spawn_lose_menu)
            .add_systems(Update, query_buttons.run_if(in_state(GameState::Lose)));
    }
}

fn check_lose(
    health_query: Query<&Health, With<Player>>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    let health = health_query.single();

    if health.0 == 0.0 {
        game_state.set(GameState::Lose);
    }
}

fn spawn_splash_screen(commands: Commands) {
    spawn_menu(
        commands,
        "Rocket Game",
        Vec::from([ButtonType::Play, ButtonType::Exit]),
        AppState::Splash,
        GameState::Running,
    );
}

fn spawn_pause_menu(commands: Commands) {
    spawn_menu(
        commands,
        "Paused",
        Vec::from([ButtonType::Play, ButtonType::Splash, ButtonType::Exit]),
        AppState::Game,
        GameState::Paused,
    );
}

fn spawn_lose_menu(commands: Commands) {
    spawn_menu(
        commands,
        "Maybe next time...",
        Vec::from([ButtonType::Play, ButtonType::Splash, ButtonType::Exit]),
        AppState::Game,
        GameState::Lose,
    );
}

fn spawn_win_menu(commands: Commands) {
    spawn_menu(
        commands,
        "Hooray!!",
        Vec::from([ButtonType::Play, ButtonType::Splash, ButtonType::Exit]),
        AppState::Game,
        GameState::Win,
    );
}
fn spawn_hud(mut commands: Commands) {
    let hud = commands
        .spawn((
            StateScoped(AppState::Game),
            Node {
                // fill the entire window
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Start,
                padding: UiRect::all(MARGIN),
                row_gap: MARGIN,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                HealthBar,
                Node {
                    // width: Val::Percent(25.0),
                    height: Val::Percent(3.0),
                    padding: UiRect::left(Val::Percent(100.0)),
                    ..default()
                },
                BackgroundColor(Srgba::hex("#3368dc").unwrap().into()),
            ));
        })
        .id();

    commands.insert_resource(HUD { hud });
}
fn update_hud(
    health_query: Query<&Health, With<Player>>,
    mut healthbar_query: Query<&mut Node, With<HealthBar>>,
) {
    let health = health_query.single();
    let mut healthbar = healthbar_query.single_mut();

    healthbar.padding = UiRect::left(Val::Percent(health.0));
}

fn toggle_pause_menu(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameState::Paused => {
                next.set(GameState::Running);
            }
            GameState::Running => {
                next.set(GameState::Paused);
            }
            _ => {}
        }
    }
}
