use iced::widget::{Column, button, column, container, radio, row, text};
use iced::{Alignment, Element, Length};
use iced_aw::number_input;

#[derive(Default)]
pub struct StartScreen {
    pub difficulty: Option<Difficulty>,
    pub custom_w: usize,
    pub custom_h: usize,
    pub custom_mines: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Custom,
}

#[derive(Clone)]
pub enum Message {
    SetDifficulty(Difficulty),
    SetCustomWidth(usize),
    SetCustomHeight(usize),
    SetCustomMines(u32),
    StartGame,
}

impl StartScreen {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::SetDifficulty(difficulty) => self.difficulty = Some(difficulty),
            Message::SetCustomWidth(width) => self.custom_w = width,
            Message::SetCustomHeight(height) => self.custom_h = height,
            Message::SetCustomMines(mines) => self.custom_mines = mines,
            Message::StartGame => (),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        container(
            column![
                text("Сапёр").size(30),
                radio(
                    "Простой",
                    Difficulty::Easy,
                    self.difficulty,
                    Message::SetDifficulty
                )
                .width(150),
                radio(
                    "Средний",
                    Difficulty::Medium,
                    self.difficulty,
                    Message::SetDifficulty
                )
                .width(150),
                radio(
                    "Сложный",
                    Difficulty::Hard,
                    self.difficulty,
                    Message::SetDifficulty
                )
                .width(150),
                radio(
                    "Свой",
                    Difficulty::Custom,
                    self.difficulty,
                    Message::SetDifficulty
                )
                .width(150),
                self.custom_difficulty_form(),
                button("Играть!").on_press(Message::StartGame)
            ]
            .width(Length::Fill)
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .align_y(Alignment::Center)
        .height(Length::Fill)
        .into()
    }

    fn custom_difficulty_form(&self) -> Column<'_, Message> {
        if let Some(Difficulty::Custom) = self.difficulty {
            column![
                row![
                    text("Ширина поля").width(150),
                    number_input(&self.custom_w, 1..=100, Message::SetCustomWidth).width(150),
                ],
                row![
                    text("Высота поля").width(150),
                    number_input(&self.custom_h, 1..=100, Message::SetCustomHeight).width(150)
                ],
                row![
                    text("Кол-во мин").width(150),
                    number_input(&self.custom_mines, 1..=10000, Message::SetCustomMines).width(150)
                ],
            ]
            .spacing(5)
            .padding(10)
        } else {
            column![]
        }
    }
}
