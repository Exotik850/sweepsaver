use crate::game::{Game, Pos, Tile, do_3x3_area};

pub enum SolverTile {
    Hidden,
    Flagged,
    Revealed(u8),
}

impl Game {
    pub fn get_solver_tile(&self, pos: Pos) -> Option<SolverTile> {
        self.get_tile(pos).map(std::convert::Into::into)
    }

    pub fn for_each_solver_tile<F>(&self, mut f: F)
    where
        F: FnMut(Pos, SolverTile),
    {
        for y in 0..self.height() {
            for x in 0..self.width() {
                let pos = Pos::new(x, y);
                if let Some(solver_tile) = self.get_solver_tile(pos) {
                    f(pos, solver_tile);
                }
            }
        }
    }

    fn matches_around<F>(&self, pos: Pos, predicate: F) -> u8
    where
        F: Fn(SolverTile) -> bool,
    {
        let mut count = 0;
        do_3x3_area(pos, self.width(), self.height(), |p| {
            if let Some(solver_tile) = self.get_solver_tile(p)
                && predicate(solver_tile)
            {
                count += 1;
            }
        });
        count
    }

    pub fn flagged_around(&self, pos: Pos) -> u8 {
        self.matches_around(pos, |tile| matches!(tile, SolverTile::Flagged))
    }

    pub fn revealed_around(&self, pos: Pos) -> u8 {
        self.matches_around(pos, |tile| matches!(tile, SolverTile::Revealed(_)))
    }

    pub fn hidden_around(&self, pos: Pos) -> u8 {
        self.matches_around(pos, |tile| matches!(tile, SolverTile::Hidden))
    }
}

impl From<Tile> for SolverTile {
    fn from(tile: Tile) -> Self {
        match tile {
            Tile::Hidden(_) => SolverTile::Hidden,
            Tile::Flag(_) => SolverTile::Flagged,
            Tile::HitMine => SolverTile::Revealed(9), // Represent hit mine as 9
            Tile::Revealed(count) => SolverTile::Revealed(count),
        }
    }
}

pub struct MineSolver {
    buffer: Vec<SolverMove>,
}

pub enum SolverMove {
    Reveal(Pos),
    Flag(Pos),
}

impl SolverMove {
    pub fn apply(self, game: &mut Game) -> Option<bool> {
        match self {
            SolverMove::Reveal(pos) => {
                let res = game.reveal(pos);
                Some(res.is_some_and(|r| r.is_err()))
            }
            SolverMove::Flag(pos) => {
                game.flag(pos);
                None
            }
        }
    }
}

impl MineSolver {
    pub fn new() -> Self {
        MineSolver {
            buffer: Vec::with_capacity(100),
        }
    }

    fn random_pos(&self, game: &Game) -> Option<Pos> {
        let w = game.width();
        let h = game.height();
        if w == 0 || h == 0 {
            return None;
        }
        let i = fastrand::usize(..w as usize * h as usize);
        let x = (i % w as usize) as u16;
        let y = (i / w as usize) as u16;
        Some(Pos::new(x, y))
    }

    pub fn next_move(&mut self, game: &Game) -> Option<SolverMove> {
        self.buffer.clear();
        game.for_each_solver_tile(|pos, solver_tile| {
            // if there are more hidden tiles around a revealed tile than the number of mines it indicates, we can reveal one of the hidden tiles
            let SolverTile::Revealed(count) = solver_tile else {
                return;
            };
            let hidden_count = game.hidden_around(pos);
            let flagged_count = game.flagged_around(pos);
            if hidden_count > 0 {
                if flagged_count == count {
                    // All mines around this tile are flagged, we can reveal a hidden tile
                    do_3x3_area(pos, game.width(), game.height(), |p| {
                        if let Some(SolverTile::Hidden) = game.get_solver_tile(p) {
                            self.buffer.push(SolverMove::Reveal(p));
                        }
                    });
                } else if flagged_count + hidden_count == count {
                    // All hidden tiles around this tile are mines, we can flag a hidden tile
                    do_3x3_area(pos, game.width(), game.height(), |p| {
                        if let Some(SolverTile::Hidden) = game.get_solver_tile(p) {
                            self.buffer.push(SolverMove::Flag(p));
                        }
                    });
                }
            }
        });
        if self.buffer.is_empty() {
            self.random_pos(game).map(SolverMove::Reveal)
        } else {
            let idx = fastrand::usize(..self.buffer.len());
            Some(self.buffer.remove(idx))
        }
    }
}
