use iced::widget::{MouseArea, button, column, mouse_area, row, text};
use iced::{Alignment, Element, Length};

use minesweeper::{Coords, GameState, Minesweeper, MinesweeperCell};

pub struct GameScreen {
    pub game: Minesweeper,
}

#[derive(Clone)]
pub enum Message {
    Reveal(Coords),
    Flag(Coords),
    Chord(Coords),
    Reset,
}

impl GameScreen {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Chord(coords) => self.game.chord(coords),
            Message::Reveal(coords) => self.game.reveal(coords),
            Message::Flag(coords) => self.game.toggle_flag(coords),
            Message::Reset => (),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            row![
                text(format!(
                    "🚩 {}",
                    self.game.mines_count - self.game.flagged_count
                )),
                text(match self.game.game_state {
                    GameState::NotFilled => "Нажмите, чтобы начать",
                    GameState::Playing => "Игра",
                    GameState::GameOver => "Game over!",
                    GameState::Finished => "Вы победили!",
                })
                .align_x(Alignment::Center)
                .width(Length::Fill),
                button("Завершить")
                    .style(button::subtle)
                    .on_press(Message::Reset)
            ]
            .padding(10),
            column(self.game.board.iter().enumerate().map(|(y, _row)| {
                row(_row.iter().enumerate().map(|(x, cell)| {
                    GameScreen::game_cell(Coords { x, y }, cell, &self.game.game_state).into()
                }))
                .spacing(5)
                .into()
            }))
            .spacing(5)
        ]
        .align_x(Alignment::Center)
        .spacing(10)
        .into()
    }

    fn game_cell<'a>(
        coords: Coords,
        cell: &'a MinesweeperCell,
        game_state: &'a GameState,
    ) -> MouseArea<'a, Message> {
        mouse_area(
            if let GameState::GameOver = game_state
                && cell.is_bomb
            {
                button("💣").style(button::danger)
            } else if cell.is_revealed {
                if cell.mines_nearby == 0 {
                    button("")
                } else {
                    button(text(cell.mines_nearby)).on_press(Message::Chord(coords))
                }
                .style(button::subtle)
            } else if cell.is_flagged {
                button("🚩")
            } else {
                button("").on_press(Message::Reveal(coords))
            }
            .height(30)
            .width(30),
        )
        .on_right_press(Message::Flag(coords))
    }
}
