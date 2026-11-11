#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Pos {
    pub x: u16,
    pub y: u16,
}

impl Pos {
    pub fn new(x: u16, y: u16) -> Self {
        Pos { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IsMine {
    Mine,
    Empty,
}

impl IsMine {
    pub fn is_mine(&self) -> bool {
        matches!(self, IsMine::Mine)
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, IsMine::Empty)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Hidden(IsMine),
    Flag(IsMine),
    HitMine,
    Revealed(u8),
}

impl Tile {
    pub fn is_mine(&self) -> bool {
        match self {
            Tile::Hidden(is_mine) => is_mine.is_mine(),
            Tile::Flag(is_mine) => is_mine.is_mine(),
            Tile::HitMine => true,
            Tile::Revealed(_) => false,
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Tile::Hidden(is_mine) => is_mine.is_empty(),
            Tile::Flag(is_mine) => is_mine.is_empty(),
            Tile::HitMine => false,
            Tile::Revealed(_) => true,
        }
    }

    pub fn is_revealed(&self) -> bool {
        matches!(self, Tile::Revealed(_) | Tile::HitMine)
    }

    pub fn is_flagged(&self) -> bool {
        matches!(self, Tile::Flag(_))
    }

    pub fn is_hidden(&self) -> bool {
        matches!(self, Tile::Hidden(_))
    }

    pub fn adjacent_mine_count(&self) -> Option<u8> {
        match self {
            Tile::Revealed(count) => Some(*count),
            _ => None,
        }
    }
}

pub fn do_3x3_area<F>(center: Pos, width: u16, height: u16, mut func: F)
where
    F: FnMut(Pos),
{
    for dy in -1i16..=1 {
        for dx in -1i16..=1 {
            let nx = center.x as i16 + dx;
            let ny = center.y as i16 + dy;
            if nx >= 0 && ny >= 0 && (nx as u16) < width && (ny as u16) < height {
                func(Pos::new(nx as u16, ny as u16));
            }
        }
    }
}

pub struct Game {
    width: u16,
    height: u16,
    tiles: Vec<Tile>,
    first: bool,
}

impl Game {
    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    pub fn new(width: u16, height: u16, mine_count: u16) -> Self {
        let total_tiles = width * height;
        let mut tiles: Vec<_> = (0..mine_count)
            .map(|_| Tile::Hidden(IsMine::Mine))
            .chain((mine_count..total_tiles).map(|_| Tile::Hidden(IsMine::Empty)))
            .collect();
        fastrand::shuffle(&mut tiles);
        Game {
            width,
            height,
            tiles,
            first: true,
        }
    }

    pub fn area(&self) -> u16 {
        self.width * self.height
    }

    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x < self.width && pos.y < self.height
    }

    pub fn get_tile(&self, pos: Pos) -> Option<Tile> {
        if self.in_bounds(pos) {
            Some(self.tiles[(pos.y * self.width + pos.x) as usize])
        } else {
            None
        }
    }

    fn set_tile(&mut self, pos: Pos, tile: Tile) {
        if self.in_bounds(pos) {
            self.tiles[(pos.y * self.width + pos.x) as usize] = tile;
        }
    }

    fn count_adjacent(&self, pos: Pos) -> u8 {
        let mut count = 0;
        do_3x3_area(pos, self.width, self.height, |p| {
            if let Some(tile) = self.get_tile(p)
                && tile.is_mine()
            {
                count += 1;
            }
        });
        count
    }

    fn update_reveal(&mut self, pos: Pos) {
        let Some(tile) = self.get_tile(pos) else {
            return;
        };
        if !tile.is_hidden() {
            return;
        }
        let mine_count = self.count_adjacent(pos);
        self.set_tile(pos, Tile::Revealed(mine_count));
        if mine_count != 0 {
            return;
        }
        do_3x3_area(pos, self.width, self.height, |p| {
            if p != pos {
                self.update_reveal(p);
            }
        });
    }

    pub fn flag(&mut self, pos: Pos) {
        let Some(tile) = self.get_tile(pos) else {
            return;
        };
        match tile {
            Tile::Hidden(is_mine) => {
                self.set_tile(pos, Tile::Flag(is_mine));
            }
            Tile::Flag(is_mine) => {
                self.set_tile(pos, Tile::Hidden(is_mine));
            }
            _ => {}
        }
    }

    fn hit_mines(&mut self) {
        self.tiles.iter_mut().for_each(|tile| {
            if let Tile::Hidden(is_mine) = tile {
                if is_mine.is_mine() {
                    *tile = Tile::HitMine;
                }
            }
        });
    }

    /// Reveals the tile at the given position.
    ///
    /// Returns `None` if the position is out of bounds.
    ///
    /// Returns `Some(Ok(()))` if the tile was successfully revealed and is not
    /// a mine.
    ///
    /// Returns `Some(Err(()))` if the tile was a mine and the game is over.
    pub fn reveal(&mut self, pos: Pos) -> Option<Result<(), ()>> {
        let tile = self.get_tile(pos)?;
        if tile.is_flagged() || tile.is_revealed() {
            return Some(Ok(()));
        }
        match tile {
            Tile::Hidden(is_mine) => {
                // make sure the first click is never a mine
                if self.first {
                    self.first = false;
                    if is_mine.is_mine() {
                        // regenerate the board until the first click is not a mine
                        *self = Self::new(
                            self.width,
                            self.height,
                            self.tiles.iter().filter(|t| t.is_mine()).count() as u16,
                        );
                        return self.reveal(pos);
                    }
                }
                
                if is_mine.is_mine() {
                    self.hit_mines();
                    Some(Err(()))
                } else {
                    self.update_reveal(pos);
                    Some(Ok(()))
                }
            }
            _ => Some(Ok(())),
        }
    }

    pub fn winning(&self) -> bool {
        self.tiles
            .iter()
            .all(|tile| tile.is_revealed() || (tile.is_flagged() && tile.is_mine()))
    }
}
