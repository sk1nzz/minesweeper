use rand::prelude::*;

pub struct Minesweeper {
    pub board: Vec<Vec<MinesweeperCell>>,
    width: usize,
    height: usize,
    mines_count: u32,
    flagged_count: u32,
    game_over: bool,
}

impl Minesweeper {
    pub fn new(w: usize, h: usize, mines: u32) -> Self {
        let mut rows = Vec::with_capacity(h);
        for _ in 0..h {
            let mut row = Vec::with_capacity(w);
            for _ in 0..w {
                row.push(MinesweeperCell::default())
            }
            rows.push(row);
        }

        Self {
            board: rows,
            width: w,
            height: h,
            mines_count: mines,
            flagged_count: 0,
            game_over: false,
        }
    }

    pub fn fill_bombs(&mut self, x: usize, y: usize) {
        let mut rng = rand::rng();

        for _ in 0..self.mines_count {
            loop {
                let rx = rng.random_range(0..self.width);
                let ry = rng.random_range(0..self.height);

                if !(rx == x && ry == y) {
                    self.board[ry][rx].is_bomb = true;
                    for (nx, ny) in get_nearby_coords(rx, ry) {
                        if let Some(row) = self.board.get_mut(ny) {
                            if let Some(cell) = row.get_mut(nx) {
                                cell.mines_nearby += 1;
                            }
                        }
                    }
                    break;
                }
            }
        }
    }
}

#[derive(Default)]
pub struct MinesweeperCell {
    pub is_bomb: bool,
    pub is_flagged: bool,
    pub is_revealed: bool,
    pub mines_nearby: u8,
}

fn get_nearby_coords(x: usize, y: usize) -> [(usize, usize); 8] {
    [
        (x - 1, y - 1),
        (x, y - 1),
        (x + 1, y - 1),
        (x + 1, y),
        (x + 1, y + 1),
        (x, y + 1),
        (x - 1, y + 1),
        (x - 1, y),
    ]
}
