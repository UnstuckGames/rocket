use crate::elements::button::ButtonType;
use crate::*;

pub fn spawn_menu(
    mut commands: Commands,
    menu_text: &str,
    button_vec: Vec<ButtonType>,
    app_state: AppState,
    game_state: GameState,
) {
    let menu = commands
        .spawn((Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            ..default()
        },))
        .with_children(|p| {
            #[cfg(feature = "other_dev_tools")]
            println!("Spawning buttons now");
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                // flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_child((
                Text::new(menu_text),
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
            // BUTTONS
            .with_children(|p| {
                button_vec.iter().for_each(|button| button.spawn(p));
            });
        })
        .id();

    let state = match app_state {
        AppState::Game => match game_state {
            GameState::Running => StateType::Game(GameState::Running),
            GameState::Paused => StateType::Game(GameState::Paused),
            GameState::Win => StateType::Game(GameState::Win),
            GameState::Lose => StateType::Game(GameState::Lose),
        },
        AppState::Splash => StateType::App(AppState::Splash),
        AppState::Loading => StateType::App(AppState::Loading),
    };

    if let StateType::App(scoped_state) = state {
        commands.entity(menu).insert(StateScoped(scoped_state));
    } else if let StateType::Game(scoped_state) = state {
        commands.entity(menu).insert(StateScoped(scoped_state));
    } else {
    }
}
