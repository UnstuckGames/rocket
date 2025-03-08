use crate::*;

#[derive(Component, Clone, Copy, Debug)]
#[require(Button)]
pub enum ButtonType {
    Play,
    Splash,
    Exit,
}

impl ButtonType {
    pub fn spawn(&self, node_parent: &mut ChildBuilder) {
        let button_type = *self;

        let (border_color_hex, background_color_hex) = match button_type {
            ButtonType::Play => ("#2b0f54", "#3368dc"),
            ButtonType::Splash => ("#2b0f54", "#3368dc"),
            ButtonType::Exit => ("#2b0f54", "#3368dc"),
        };

        node_parent
            .spawn((
                button_type,
                Node {
                    width: Val::Px(150.0),
                    height: Val::Px(65.0),
                    border: UiRect::all(Val::Px(5.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::all(Val::Px(50.0)),
                    ..default()
                },
                BorderColor(Srgba::hex(border_color_hex).unwrap().into()),
                BorderRadius::MAX,
                BackgroundColor(Srgba::hex(background_color_hex).unwrap().into()),
            ))
            .with_child((
                Text::new(match button_type {
                    ButtonType::Play => "Play",
                    ButtonType::Splash => "Menu",
                    ButtonType::Exit => "Exit",
                }),
                TextFont {
                    font_size: 33.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
            ));
    }

    pub fn handle(
        &self,
        interaction: &Interaction,
        color: &mut BackgroundColor,
        app_state: &Res<State<AppState>>,
        next_app_state: &mut ResMut<NextState<AppState>>,
        game_state: &Option<Res<State<GameState>>>,
        next_game_state: &mut ResMut<NextState<GameState>>,
        exit: &mut EventWriter<AppExit>,
    ) {
        let button_type = *self;
        match button_type {
            ButtonType::Play => match *interaction {
                Interaction::Pressed => match app_state.get() {
                    AppState::Game => match game_state.as_ref().unwrap().get() {
                        GameState::Lose => next_app_state.set(AppState::Loading),
                        GameState::Win => next_app_state.set(AppState::Loading),
                        GameState::Paused => next_game_state.set(GameState::Running),
                        GameState::Running => {}
                    },
                    AppState::Splash => {
                        next_app_state.set(AppState::Loading);
                    }
                    AppState::Loading => {}
                },
                Interaction::Hovered => {
                    *color = Srgba::hex("#49e7ec").unwrap().into();
                }
                Interaction::None => {
                    *color = Srgba::hex("#3368dc").unwrap().into();
                }
            },
            ButtonType::Splash => match *interaction {
                Interaction::Pressed => {
                    next_app_state.set(AppState::Splash);
                }
                Interaction::Hovered => {
                    *color = Srgba::hex("#49e7ec").unwrap().into();
                }
                Interaction::None => {
                    *color = Srgba::hex("#3368dc").unwrap().into();
                }
            },
            ButtonType::Exit => match *interaction {
                Interaction::Pressed => {
                    exit.send(AppExit::Success);
                }
                Interaction::Hovered => {
                    *color = Srgba::hex("#49e7ec").unwrap().into();
                }
                Interaction::None => {
                    *color = Srgba::hex("#3368dc").unwrap().into();
                }
            },
        }
    }
}

pub fn query_buttons(
    mut buttons_query: Query<
        (&Interaction, &mut BackgroundColor, &ButtonType),
        (Changed<Interaction>, With<ButtonType>),
    >,
    app_state: Res<State<AppState>>,
    mut next_app_state: ResMut<NextState<AppState>>,
    game_state: Option<Res<State<GameState>>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut exit: EventWriter<AppExit>,
) {
    for (interaction, mut color, button_type) in &mut buttons_query {
        button_type.handle(
            interaction,
            &mut color,
            &app_state,
            &mut next_app_state,
            &game_state,
            &mut next_game_state,
            &mut exit,
        );
    }
}
