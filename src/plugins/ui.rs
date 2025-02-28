use crate::*;

use crate::plugins::player::{Health, Player};

#[derive(Component)]
#[require(Button)]
pub struct PlayButton;

#[derive(Component)]
#[require(Button)]
pub struct ExitButton;

#[derive(Component)]
#[require(Button)]
pub struct SplashButton;

pub struct UIPlugin;

#[derive(Component)]
pub struct HealthBar;

#[derive(Resource)]
pub struct HUD {
    pub hud: Entity,
}

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(AppState::Loading), spawn_hud)
            .add_systems(Update, (update_hud).run_if(in_state(AppState::Game)))
            .add_systems(Update, toggle_pause_menu.run_if(in_state(AppState::Game)))
            .add_systems(OnEnter(GameState::Paused), spawn_pause_menu)
            .add_systems(Update, pause_buttons.run_if(in_state(GameState::Paused)));
    }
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
    mut physics: ResMut<Time<Physics>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameState::Paused => {
                physics.unpause();
                next.set(GameState::Running);
            }
            GameState::Running => {
                physics.pause();
                next.set(GameState::Paused);
            }
        }
    }
}

fn spawn_pause_menu(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            StateScoped(GameState::Paused),
        ))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                // flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_child((
                Text::new("Rocket Game"),
                TextFont {
                    font_size: 130.0,
                    ..default()
                },
                TextLayout::new_with_justify(JustifyText::Center),
            ));
            p.spawn(Node {
                flex_direction: FlexDirection::Row,
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    PlayButton,
                    Node {
                        width: Val::Px(150.0),
                        height: Val::Px(65.0),
                        border: UiRect::all(Val::Px(5.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::all(Val::Px(50.0)),
                        ..default()
                    },
                    BorderColor(Srgba::hex("#2B0F54").unwrap().into()),
                    BorderRadius::MAX,
                    BackgroundColor(Srgba::hex("#3368dc").unwrap().into()),
                ))
                .with_child((
                    Text::new("Play"),
                    TextFont {
                        font_size: 33.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                ));

                p.spawn((
                    SplashButton,
                    Node {
                        width: Val::Px(150.0),
                        height: Val::Px(65.0),
                        border: UiRect::all(Val::Px(5.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::all(Val::Px(50.0)),
                        ..default()
                    },
                    BorderColor(Srgba::hex("#2B0F54").unwrap().into()),
                    BorderRadius::MAX,
                    BackgroundColor(Srgba::hex("#3368dc").unwrap().into()),
                ))
                .with_child((
                    Text::new("Menu"),
                    TextFont {
                        font_size: 33.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                ));

                p.spawn((
                    ExitButton,
                    Node {
                        width: Val::Px(150.0),
                        height: Val::Px(65.0),
                        border: UiRect::all(Val::Px(5.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        margin: UiRect::all(Val::Px(50.0)),
                        ..default()
                    },
                    BorderColor(Srgba::hex("#2B0F54").unwrap().into()),
                    BorderRadius::MAX,
                    BackgroundColor(Srgba::hex("#ff8142").unwrap().into()),
                ))
                .with_child((
                    Text::new("Exit"),
                    TextFont {
                        font_size: 33.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                ));
            });
        });
}

fn pause_buttons(
    mut play_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<PlayButton>),
    >,
    mut physics: ResMut<Time<Physics>>,
    mut app_state: ResMut<NextState<AppState>>,
    mut game_state: ResMut<NextState<GameState>>,

    mut splash_query: Query<
        (&Interaction, &mut BackgroundColor),
        (
            Changed<Interaction>,
            With<SplashButton>,
            Without<PlayButton>,
        ),
    >,
    mut exit_query: Query<
        (&Interaction, &mut BackgroundColor),
        (
            Changed<Interaction>,
            With<ExitButton>,
            Without<PlayButton>,
            Without<SplashButton>,
        ),
    >,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut color) in &mut play_query {
        match *interaction {
            Interaction::Pressed => {
                game_state.set(GameState::Running);
                physics.unpause();
            }
            Interaction::Hovered => {
                *color = Srgba::hex("#49e7ec").unwrap().into();
            }
            Interaction::None => {
                *color = Srgba::hex("#3368dc").unwrap().into();
            }
        }
    }

    for (interaction, mut color) in &mut splash_query {
        match *interaction {
            Interaction::Pressed => {
                // game_state.set(GameState::Running);
                app_state.set(AppState::Splash);
                physics.unpause();
            }
            Interaction::Hovered => {
                *color = Srgba::hex("#49e7ec").unwrap().into();
            }
            Interaction::None => {
                *color = Srgba::hex("#3368dc").unwrap().into();
            }
        }
    }

    for (interaction, mut color) in &mut exit_query {
        match *interaction {
            Interaction::Pressed => {
                exit.send(AppExit::Success);
            }
            Interaction::Hovered => {
                *color = Srgba::hex("#ffda45").unwrap().into();
            }
            Interaction::None => {
                *color = Srgba::hex("#ff8142").unwrap().into();
            }
        }
    }
}
