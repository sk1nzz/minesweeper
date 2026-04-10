use std::collections::VecDeque;

use rand::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct BoardSize {
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Coords {
    pub x: usize,
    pub y: usize,
}

pub struct Minesweeper {
    pub board: Vec<Vec<MinesweeperCell>>,
    pub game_state: GameState,
    size: BoardSize,
    pub mines_count: u32,
    pub flagged_count: u32,
    pub revealed_count: u32,
}

pub enum GameState {
    NotFilled,
    Playing,
    GameOver,
    Finished,
}

impl Minesweeper {
    pub fn new(size: BoardSize, mines: u32) -> Self {
        if size.width * size.height < mines as usize {
            panic!("More mines than cells!");
        }
        Self {
            board: vec![vec![MinesweeperCell::default(); size.width]; size.height],
            game_state: GameState::NotFilled,
            size: size,
            mines_count: mines,
            flagged_count: 0,
            revealed_count: 0,
        }
    }

    fn get_random_safe_coords(&self, avoid_coords: Coords) -> Coords {
        let mut rng = rand::rng();

        loop {
            let rx = rng.random_range(0..self.size.width);
            let ry = rng.random_range(0..self.size.height);

            if !(rx == avoid_coords.x && ry == avoid_coords.y) && !self.board[ry][rx].is_bomb {
                break Coords { x: rx, y: ry };
            }
        }
    }

    fn get_nearby_coords(&self, Coords { x: cx, y: cy }: Coords) -> Vec<Coords> {
        let directions: [(isize, isize); 8] = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
        ];

        let mut res = Vec::with_capacity(8);
        for (dx, dy) in directions {
            let x = cx as isize + dx;
            let y = cy as isize + dy;

            if 0 <= x && x < self.size.width as isize && 0 <= y && y < self.size.height as isize {
                res.push(Coords {
                    x: x as usize,
                    y: y as usize,
                })
            }
        }
        res
    }

    fn fill_bombs(&mut self, init_coords: Coords) {
        self.game_state = GameState::Playing;
        for _ in 0..self.mines_count {
            let rand_coords = self.get_random_safe_coords(init_coords);

            self.board[rand_coords.y][rand_coords.x].is_bomb = true;
            for Coords { x, y } in self.get_nearby_coords(rand_coords) {
                self.board[y][x].mines_nearby += 1;
            }
        }
    }

    fn flood_reveal(&mut self, c: Coords) {
        self._reveal(c);
        let mut queue = VecDeque::from([c]);

        while !queue.is_empty() {
            let qc = queue.pop_front().unwrap();
            let cell = &self.board[qc.y][qc.x];
            if cell.mines_nearby == 0 {
                for nc in self.get_nearby_coords(qc) {
                    if !self.board[nc.y][nc.x].is_revealed {
                        self._reveal(nc);
                        queue.push_back(nc);
                    }
                }
            }
        }
    }

    pub fn chord(&mut self, c: Coords) {
        let cell = &self.board[c.y][c.x];
        if !cell.is_revealed {
            return;
        }
        let mut flag_count = 0;
        let nearby = self.get_nearby_coords(c);
        for nc in &nearby {
            if self.board[nc.y][nc.x].is_flagged {
                flag_count += 1;
            }
        }
        if flag_count == cell.mines_nearby {
            for nc in &nearby {
                if !self.board[nc.y][nc.x].is_flagged {
                    self.reveal(*nc);
                }
            }
        }
    }

    fn _reveal(&mut self, c: Coords) {
        let cell = &mut self.board[c.y][c.x];
        self.revealed_count += 1;
        cell.is_revealed = true;
    }

    pub fn reveal(&mut self, c: Coords) {
        match self.game_state {
            GameState::NotFilled => self.fill_bombs(c),
            GameState::GameOver | GameState::Finished => return,
            _ => (),
        }

        let cell = &mut self.board[c.y][c.x];

        if cell.is_bomb {
            self.game_state = GameState::GameOver;
        } else if !cell.is_revealed {
            if cell.mines_nearby == 0 {
                self.flood_reveal(c);
            } else {
                self._reveal(c);
            }

            if (self.size.height * self.size.width) as i32 - self.revealed_count as i32
                == self.mines_count as i32
            {
                self.game_state = GameState::Finished;
            }
        }
    }

    pub fn toggle_flag(&mut self, coords: Coords) {
        let cell = &mut self.board[coords.y][coords.x];
        cell.is_flagged = !cell.is_flagged;
        if cell.is_flagged {
            self.flagged_count += 1;
        } else {
            self.flagged_count -= 1;
        }
    }
}

#[derive(Default, Clone)]
pub struct MinesweeperCell {
    pub is_bomb: bool,
    pub is_flagged: bool,
    pub is_revealed: bool,
    pub mines_nearby: u8,
}
