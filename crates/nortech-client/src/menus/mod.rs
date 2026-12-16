use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use crate::{menus::view::MenuViewPlugin, player::gamepad, sets::ClientSet};

pub mod view;

pub struct MenuPlugin;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Menu {
    #[default]
    None,
    Pause,
    Server,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct InMenu;

impl ComputedStates for InMenu {
    type SourceStates = Menu;

    fn compute(menu: Menu) -> Option<Self> {
        menu.is_some().then_some(Self)
    }
}

impl Menu {
    pub fn is_some(self) -> bool {
        self != Self::None
    }
}

impl MenuPlugin {
    fn release_cursor(mut cursor_options: Single<&mut CursorOptions>) {
        cursor_options.visible = true;
        cursor_options.grab_mode = CursorGrabMode::None;
    }

    fn grab_cursor(mut cursor_options: Single<&mut CursorOptions>) {
        cursor_options.visible = false;
        cursor_options.grab_mode = CursorGrabMode::Locked;
    }

    fn menu_keys(
        keys: Res<ButtonInput<KeyCode>>,
        gamepads: Query<&Gamepad>,
        menu: Res<State<Menu>>,
        mut next: ResMut<NextState<Menu>>,
    ) {
        if keys.just_pressed(KeyCode::Escape) {
            match menu.get() {
                Menu::None => next.set(Menu::Pause),
                _ => next.set(Menu::None),
            }
        } else if menu.is_some() && gamepad::close_menu(&gamepads) {
            next.set(Menu::None);
        }
    }
}

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MenuViewPlugin)
            .insert_state(Menu::None)
            .add_computed_state::<InMenu>()
            .add_systems(OnExit(Menu::None), Self::release_cursor)
            .add_systems(OnEnter(Menu::None), Self::grab_cursor)
            .add_systems(Update, Self::menu_keys.in_set(ClientSet::Input));
    }
}
