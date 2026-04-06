use iced::{
    Alignment, Element, Length,
    widget::{
        Column, Container, MouseArea, button, column, container, mouse_area, row, space, text,
        text_input,
    },
};
use minesweeper::{BoardSize, Coords, Minesweeper, MinesweeperCell};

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
    Chord(Coords),
    Reset,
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
            Message::Chord(coords) => self.game.as_mut().unwrap().chord(coords),
            Message::Reveal(coords) => self.game.as_mut().unwrap().reveal(coords),
            Message::Flag(coords) => self.game.as_mut().unwrap().toggle_flag(coords),
            Message::Reset => self.game = None,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        if let Some(game) = &self.game {
            Game::game_view(game).into()
        } else {
            self.start_view().into()
        }
    }

    fn game_view(game: &Minesweeper) -> Column<'_, Message> {
        column![
            row![
                text(format!("🚩 {}", game.mines_count - game.flagged_count)),
                space().width(Length::Fill),
                button("Сброс")
                    .style(button::subtle)
                    .on_press(Message::Reset)
            ],
            column(game.board.iter().enumerate().map(|(y, _row)| {
                row(_row
                    .iter()
                    .enumerate()
                    .map(|(x, cell)| Game::game_cell(Coords { x, y }, cell, game.game_over).into()))
                .spacing(5)
                .into()
            }))
            .spacing(5)
        ]
        .align_x(Alignment::Center)
        .spacing(10)
    }

    fn start_view(&self) -> Container<'_, Message> {
        container(
            column![
                text("Сапёр").size(30),
                text_input("Ширина", &self.width)
                    .on_input(Message::SetWidth)
                    .width(150),
                text_input("Высота", &self.height)
                    .on_input(Message::SetHeight)
                    .width(150),
                text_input("Количество мин", &self.mines)
                    .on_input(Message::SetMines)
                    .width(150),
                button("Играть!").on_press(Message::StartGame).width(150)
            ]
            .width(Length::Fill)
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .align_y(Alignment::Center)
        .height(Length::Fill)
    }

    fn game_cell(
        coords: Coords,
        cell: &MinesweeperCell,
        game_over: bool,
    ) -> MouseArea<'_, Message> {
        mouse_area(
            if game_over && cell.is_bomb {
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
