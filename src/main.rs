use iced::{
    Font,
    widget::{Button, Column, MouseArea, Row, button, column, mouse_area, row, text, text_input},
};
use iced_test::{BoardSize, Coords, Minesweeper, MinesweeperCell};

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

#[derive(Clone)]
enum Message {
    SetWidth(String),
    SetHeight(String),
    SetMines(String),
    StartGame,
    Reveal(Coords),
    Flag(Coords),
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
                let game = Minesweeper::new(
                    BoardSize {
                        width: w,
                        height: h,
                    },
                    mines,
                );
                self.game = Some(game);
            }
            Message::Reveal(coords) => self.game.as_mut().unwrap().reveal(coords),
            Message::Flag(coords) => self.game.as_mut().unwrap().toggle_flag(coords),
        }
    }

    fn view(&self) -> Column<'_, Message> {
        if let Some(game) = &self.game {
            column(game.board.iter().enumerate().map(|(y, _row)| {
                row(_row
                    .iter()
                    .enumerate()
                    .map(|(x, cell)| game_cell(Coords { x, y }, cell).into()))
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

fn game_cell(coords: Coords, cell: &MinesweeperCell) -> MouseArea<'_, Message> {
    mouse_area(
        if cell.is_revealed {
            button(text(cell.mines_nearby))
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
