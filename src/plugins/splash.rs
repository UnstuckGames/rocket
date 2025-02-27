use crate::*;

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct ExitButton;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Splash), spawn_splash_screen)
            .add_systems(Update, (button_system).run_if(in_state(GameState::Splash)));
    }
}

fn spawn_splash_screen(mut commands: Commands) {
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
            StateScoped(GameState::Splash),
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
                    Button,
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
                    ExitButton,
                    Button,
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

fn button_system(
    mut play_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<PlayButton>),
    >,
    mut next: ResMut<NextState<GameState>>,
    mut exit_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ExitButton>, Without<PlayButton>),
    >,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut color) in &mut play_query {
        match *interaction {
            Interaction::Pressed => {
                next.set(GameState::Loading);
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
