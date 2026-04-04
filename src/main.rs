use iced::{
    Font,
    widget::{Button, Column, Row, button, column, row, text, text_input},
};
use iced_test::{Minesweeper, MinesweeperCell};

pub fn main() -> iced::Result {
    iced::run(Game::update, Game::view)
}

#[derive(Default)]
struct Game {
    game: Option<Minesweeper>,
    width: String,
    height: String,
    mines: String,
}

#[derive(Debug, Clone)]
enum Message {
    SetWidth(String),
    SetHeight(String),
    SetMines(String),
    StartGame,
}

impl Game {
    fn update(&mut self, message: Message) {
        match message {
            Message::SetWidth(w) => self.width = w,
            Message::SetHeight(h) => self.height = h,
            Message::SetMines(mines) => self.mines = mines,
            Message::StartGame => {
                let w: usize = self.width.parse().unwrap();
                let h: usize = self.height.parse().unwrap();
                let mines: u32 = self.mines.parse().unwrap();
                let game = Minesweeper::new(w, h, mines);
                self.game = Some(game);
            }
        }
    }

    fn view(&self) -> Column<'_, Message> {
        if let Some(game) = &self.game {
            column(game.board.iter().map(|_row| {
                row(_row.iter().map(|cell| game_cell(cell).into()))
                    .spacing(5)
                    .into()
            }))
            .spacing(5)
        } else {
            column![
                text("Сапёр"),
                text_input("Ширина", &self.width).on_input(Message::SetWidth),
                text_input("Высота", &self.height).on_input(Message::SetHeight),
                text_input("Количество мин", &self.mines).on_input(Message::SetMines),
                button("Играть!").on_press(Message::StartGame)
            ]
        }
    }
}

fn game_cell(cell: &MinesweeperCell) -> Button<'_, Message> {
    if cell.is_revealed {
        button(text(cell.mines_nearby))
    } else if cell.is_flagged {
        button("🚩")
    } else {
        button("")
    }
    .height(30)
    .width(30)
}
