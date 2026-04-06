use rand::prelude::*;

#[derive(Clone, Copy)]
pub struct BoardSize {
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy)]
pub struct Coords {
    pub x: usize,
    pub y: usize,
}

pub struct Minesweeper {
    pub board: Vec<Vec<MinesweeperCell>>,
    size: BoardSize,
    mines_count: u32,
    flagged_count: u32,
    is_filled: bool,
    game_over: bool,
}

impl Minesweeper {
    pub fn new(size: BoardSize, mines: u32) -> Self {
        Self {
            board: vec![vec![MinesweeperCell::default(); size.width]; size.height],
            size: size,
            mines_count: mines,
            flagged_count: 0,
            is_filled: false,
            game_over: false,
        }
    }

    fn get_random_safe_coords(&self, avoid_coords: Coords) -> Coords {
        let mut rng = rand::rng();

        loop {
            let rx = rng.random_range(0..self.size.width);
            let ry = rng.random_range(0..self.size.height);

            if !(rx == avoid_coords.x && ry == avoid_coords.y) {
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
        self.is_filled = true;
        for _ in 0..self.mines_count {
            let rand_coords = self.get_random_safe_coords(init_coords);

            self.board[rand_coords.y][rand_coords.x].is_bomb = true;
            for Coords { x, y } in self.get_nearby_coords(rand_coords) {
                self.board[y][x].mines_nearby += 1;
            }
        }
    }

    pub fn reveal(&mut self, coords: Coords) {
        if !self.is_filled {
            self.fill_bombs(coords);
        }

        let cell = &mut self.board[coords.y][coords.x];

        cell.is_revealed = true;

        if cell.is_bomb {
            self.game_over = true;
        } else if cell.mines_nearby == 0 {
            for c in self.get_nearby_coords(coords) {
                self.reveal(c);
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
