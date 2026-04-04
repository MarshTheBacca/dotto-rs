mod board;
mod menus;
mod settings;

pub struct Dotto {
    board: board::Board,
    menus: menus::Menus,
    settings: settings::Settings,
}

impl Dotto {
    pub fn new() -> Self {
        let mut settings = settings::Settings {
            board_width: 5,
            board_height: 5,
        };
        let mut board = board::Board {
            width: 5,
            height: 5,
        };
        let mut menus = menus::Menus {};
        Self {
            board: board,
            menus: menus,
            settings: settings,
        }
    }
}

impl Default for Dotto {
    fn default() -> Self {
        Self::new()
    }
}
