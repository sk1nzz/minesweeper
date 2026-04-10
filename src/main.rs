use iced::Element;
use minesweeper::{BoardSize, Minesweeper};
use start_screen::Difficulty;

mod game_screen;
mod start_screen;

pub fn main() -> iced::Result {
    iced::run(Game::update, Game::view)
}

enum Game {
    StartScreen(start_screen::StartScreen),
    GameScreen(game_screen::GameScreen),
}

#[derive(Clone)]
enum Message {
    StartScreen(start_screen::Message),
    GameScreen(game_screen::Message),
}

impl Game {
    fn update(&mut self, message: Message) {
        match message {
            Message::StartScreen(msg) => self.update_start_screen(msg),
            Message::GameScreen(msg) => self.update_game_screen(msg),
        }
    }

    fn update_start_screen(&mut self, message: start_screen::Message) {
        if let Self::StartScreen(start_scr_state) = self {
            if let start_screen::Message::StartGame = message {
                if let Some(difficulty) = start_scr_state.difficulty {
                    let size = match difficulty {
                        Difficulty::Easy => BoardSize {
                            width: 10,
                            height: 10,
                        },
                        Difficulty::Medium => BoardSize {
                            width: 20,
                            height: 20,
                        },
                        Difficulty::Hard => BoardSize {
                            width: 40,
                            height: 20,
                        },
                        Difficulty::Custom => BoardSize {
                            width: start_scr_state.custom_w,
                            height: start_scr_state.custom_h,
                        },
                    };

                    let mines = match difficulty {
                        Difficulty::Easy => 20,
                        Difficulty::Medium => 80,
                        Difficulty::Hard => 150,
                        Difficulty::Custom => start_scr_state.custom_mines,
                    };

                    *self = Self::GameScreen(game_screen::GameScreen {
                        game: Minesweeper::new(size, mines),
                    });
                }
            } else {
                start_scr_state.update(message);
            }
        }
    }

    fn update_game_screen(&mut self, message: game_screen::Message) {
        if let Self::GameScreen(game_scr_state) = self {
            match message {
                game_screen::Message::Reset => *self = Self::default(),
                _ => game_scr_state.update(message),
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self {
            Self::StartScreen(screen) => screen.view().map(Message::StartScreen),
            Self::GameScreen(screen) => screen.view().map(Message::GameScreen),
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::StartScreen(start_screen::StartScreen::default())
    }
}
