use bitboard_traits::BitboardTrait;
use bitboard_derive::Bitboard;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Piece {
    H00, H01, H02, H03, H04, H05, H06, H07, H08, H09, H10, H11, H12, H13, H14, H15, H16, H17, H18, H19, H20, H21, H22, H23, H24, H25, H26, H27, H28, H29, H30, H31, H32, H33, H34, H35, H36, H37, H38, H39, H40, H41, H42, H43, H44, H45, H46, H47, H48, H49, H50, H51, H52, H53, H54, H55, H56, H57, H58, H59
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Rotation {
    North, East, South, West
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Spin {
    None, Full, Mini
}

#[derive(Bitboard, Debug, Clone)]
pub struct Board {
    pub cols: [u64; 10]
}

#[derive(Debug, Clone)]
pub struct PieceLocation {
    pub piece: Piece,
    pub x: i8,
    pub y: i8,
    pub rotation: Rotation,
    pub spin: Spin
    // pub possible_line_clear: bool
}

impl Rotation {
    pub const fn rotate_block(&self, (x,y): (i8, i8)) -> (i8, i8) {
        match self {
            Rotation::North => (x, y),
            Rotation::East => (y, -x),
            Rotation::South => (-x, -y),
            Rotation::West => (-y, x)
        }
    }

    pub const fn rotate_blocks(&self, blocks: [(i8, i8); 6]) -> [(i8, i8); 6] {
        [
            self.rotate_block(blocks[0]),
            self.rotate_block(blocks[1]),
            self.rotate_block(blocks[2]),
            self.rotate_block(blocks[3]),
            self.rotate_block(blocks[4]),
            self.rotate_block(blocks[5])
        ]
    }

    pub const fn rotate_right(&self) -> Rotation {
        match self {
            Rotation::North => Rotation::East,
            Rotation::East => Rotation::South,
            Rotation::South => Rotation::West,
            Rotation::West => Rotation::North,
        }
    }

    pub const fn rotate_left(&self) -> Rotation {
        match self {
            Rotation::North => Rotation::West,
            Rotation::West => Rotation::South,
            Rotation::South => Rotation::East,
            Rotation::East => Rotation::North,
        }
    }

    pub const fn rotate_180(&self) -> Rotation {
        match self {
            Rotation::North => Rotation::South,
            Rotation::East => Rotation::West,
            Rotation::South => Rotation::North,
            Rotation::West => Rotation::East,
        }
    }
}

impl Piece {
    pub const fn blocks(&self) -> [(i8, i8); 6] {
        match self {
            Piece::H00 => [(-1,-1),(0,-1),(1,-1),(1,0),(2,0),(2,1)],
            Piece::H01 => [(-1,-1),(0,-1),(0,0),(1,0),(2,0),(2,1)],
            Piece::H02 => [(0,-1),(-1,0),(0,0),(1,0),(2,0),(2,1)],
            Piece::H03 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(2,1)],
            Piece::H04 => [(-1,-1),(0,-1),(1,-1),(2,-1),(1,0),(1,1)],
            Piece::H05 => [(-2,-1),(-1,-1),(0,-1),(1,-1),(1,0),(1,1)],
            Piece::H06 => [(-1,-1),(0,-1),(1,-1),(1,0),(2,0),(1,1)],
            Piece::H07 => [(-1,-1),(0,-1),(1,-1),(-1,0),(1,0),(1,1)],
            Piece::H08 => [(-1,-1),(0,-1),(-1,0),(0,0),(1,0),(1,1)],
            Piece::H09 => [(0,-1),(-2,0),(-1,0),(0,0),(1,0),(1,1)],
            Piece::H10 => [(-2,-1),(-2,0),(-1,0),(0,0),(1,0),(1,1)],
            Piece::H11 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(1,1)],
            Piece::H12 => [(-1,-1),(0,-1),(1,-1),(1,0),(1,1),(2,1)],
            Piece::H13 => [(-1,-1),(0,-1),(0,0),(1,0),(1,1),(2,1)],
            Piece::H14 => [(0,-1),(-1,0),(0,0),(1,0),(1,1),(2,1)],
            Piece::H15 => [(-2,0),(-1,0),(0,0),(1,0),(1,1),(2,1)],
            Piece::H16 => [(-1,-1),(0,-1),(1,-1),(0,0),(1,0),(0,1)],
            Piece::H17 => [(-1,-1),(0,-1),(1,-1),(-1,0),(0,0),(0,1)],
            Piece::H18 => [(-1,-1),(0,-1),(-1,0),(0,0),(1,0),(0,1)],
            Piece::H19 => [(1,-1),(-1,0),(0,0),(1,0),(2,0),(0,1)],
            Piece::H20 => [(-2,0),(-1,0),(0,0),(0,1),(1,1),(2,1)],
            Piece::H21 => [(-1,-1),(-2,0),(-1,0),(0,0),(1,0),(0,1)],
            Piece::H22 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(0,1)],
            Piece::H23 => [(-1,-1),(0,-1),(1,-1),(0,0),(0,1),(1,1)],
            Piece::H24 => [(-2,0),(-1,0),(0,0),(1,0),(0,1),(1,1)],
            Piece::H25 => [(-1,-1),(0,-1),(1,-1),(2,-1),(-1,0),(-1,1)],
            Piece::H26 => [(-2,-1),(-1,-1),(0,-1),(1,-1),(-1,0),(-1,1)],
            Piece::H27 => [(-1,-1),(0,-1),(1,-1),(-1,0),(1,0),(-1,1)],
            Piece::H28 => [(-1,-1),(0,-1),(1,-1),(-1,0),(0,0),(-1,1)],
            Piece::H29 => [(0,-1),(1,-1),(-1,0),(0,0),(1,0),(-1,1)],
            Piece::H30 => [(-1,-1),(0,-1),(1,-1),(-2,0),(-1,0),(-1,1)],
            Piece::H31 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(-1,1)],
            Piece::H32 => [(0,-1),(-1,0),(0,0),(1,0),(-1,1),(1,1)],
            Piece::H33 => [(-1,0),(0,0),(1,0),(2,0),(-1,1),(1,1)],
            Piece::H34 => [(-2,0),(-1,0),(0,0),(1,0),(-1,1),(1,1)],
            Piece::H35 => [(-1,0),(0,0),(1,0),(-1,1),(1,1),(2,1)],
            Piece::H36 => [(-1,-1),(0,-1),(1,-1),(0,0),(-1,1),(0,1)],
            Piece::H37 => [(-1,0),(0,0),(1,0),(2,0),(-1,1),(0,1)],
            Piece::H38 => [(-2,0),(-1,0),(0,0),(1,0),(-1,1),(0,1)],
            Piece::H39 => [(0,0),(1,0),(2,0),(-1,1),(0,1),(1,1)],
            Piece::H40 => [(-1,0),(0,0),(1,0),(-1,1),(0,1),(1,1)],
            Piece::H41 => [(-2,0),(-1,0),(0,0),(-1,1),(0,1),(1,1)],
            Piece::H42 => [(-1,-1),(0,-1),(1,-1),(-2,0),(-1,0),(-2,1)],
            Piece::H43 => [(0,-1),(1,-1),(-2,0),(-1,0),(0,0),(-2,1)],
            Piece::H44 => [(1,-1),(-2,0),(-1,0),(0,0),(1,0),(-2,1)],
            Piece::H45 => [(0,-1),(-2,0),(-1,0),(0,0),(1,0),(-2,1)],
            Piece::H46 => [(-1,-1),(-2,0),(-1,0),(0,0),(1,0),(-2,1)],
            Piece::H47 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(-2,1)],
            Piece::H48 => [(-2,0),(-1,0),(0,0),(1,0),(-2,1),(1,1)],
            Piece::H49 => [(-1,-1),(0,-1),(1,-1),(-1,0),(-2,1),(-1,1)],
            Piece::H50 => [(0,-1),(1,-1),(-1,0),(0,0),(-2,1),(-1,1)],
            Piece::H51 => [(0,-1),(-1,0),(0,0),(1,0),(-2,1),(-1,1)],
            Piece::H52 => [(-1,0),(0,0),(1,0),(2,0),(-2,1),(-1,1)],
            Piece::H53 => [(-1,0),(0,0),(1,0),(-2,1),(-1,1),(1,1)],
            Piece::H54 => [(0,0),(1,0),(2,0),(-2,1),(-1,1),(0,1)],
            Piece::H55 => [(-1,-1),(0,-1),(1,-1),(0,0),(0,1),(0,2)],
            Piece::H56 => [(1,-1),(-1,0),(0,0),(1,0),(0,1),(0,2)],
            Piece::H57 => [(0,-1),(-1,0),(0,0),(1,0),(0,1),(0,2)],
            Piece::H58 => [(-1,-1),(-1,0),(0,0),(1,0),(0,1),(0,2)],
            Piece::H59 => [(-2,0),(-1,0),(0,0),(1,0),(2,0),(3,0)],
        }
    }
}

macro_rules! lutify {
    (($e:expr) for $v:ident in [$($val:expr),*]) => {
        [$({
            let $v = $val;
            $e
        }),*]
    };
}

macro_rules! piece_lut {
    ($v:ident => $e:expr) => {
        lutify!(($e) for $v in [Piece::H00, Piece::H01, Piece::H02, Piece::H03, Piece::H04, Piece::H05, Piece::H06, Piece::H07, Piece::H08, Piece::H09, Piece::H10, Piece::H11, Piece::H12, Piece::H13, Piece::H14, Piece::H15, Piece::H16, Piece::H17, Piece::H18, Piece::H19, Piece::H20, Piece::H21, Piece::H22, Piece::H23, Piece::H24, Piece::H25, Piece::H26, Piece::H27, Piece::H28, Piece::H29, Piece::H30, Piece::H31, Piece::H32, Piece::H33, Piece::H34, Piece::H35, Piece::H36, Piece::H37, Piece::H38, Piece::H39, Piece::H40, Piece::H41, Piece::H42, Piece::H43, Piece::H44, Piece::H45, Piece::H46, Piece::H47, Piece::H48, Piece::H49, Piece::H50, Piece::H51, Piece::H52, Piece::H53, Piece::H54, Piece::H55, Piece::H56, Piece::H57, Piece::H58, Piece::H59])
    };
}

macro_rules! rotation_lut {
    ($v:ident => $e:expr) => {
        lutify!(($e) for $v in [Rotation::North, Rotation::East, Rotation::South, Rotation::West])
    };
}

pub const LUT: [[[(i8, i8); 6]; 4]; 60] = piece_lut!(piece => rotation_lut!(rotation => rotation.rotate_blocks(piece.blocks())));

impl PieceLocation {
    pub const fn blocks(&self) -> [(i8, i8); 6] {
        self.translate_blocks(LUT[self.piece as usize][self.rotation as usize])
    }

    const fn translate(&self, (x, y): (i8, i8)) -> (i8, i8) {
        (x + self.x, y + self.y)
    }

    const fn translate_blocks(&self, cells: [(i8, i8); 6]) -> [(i8, i8); 6] {
        [
            self.translate(cells[0]),
            self.translate(cells[1]),
            self.translate(cells[2]),
            self.translate(cells[3]),
            self.translate(cells[4]),
            self.translate(cells[5])
        ]
    }
}

impl Board {
    #[inline(always)]
    pub fn put_piece(&mut self, loc: &PieceLocation) {
        for &(x, y) in &loc.blocks() {
            self.cols[x as usize] |= 1 << y;
        }
    }

    #[inline(always)]
    pub fn remove_lines(&mut self) -> u64 {
        let lines = self.fold_and();
        for c in &mut self.cols {
            clear_lines(c, lines);
        }
        lines
    }

    #[inline(always)]
    pub fn obstructed(&self, loc: &PieceLocation) -> bool {
        for (x, y) in loc.blocks() {
            if x < 0 || x > 9 || y < 0 {
                continue;
            }
            if self.cols[x as usize] & (1 << y) > 0 {
                return true;
            }
        }
        false
    }

    #[inline(always)]
    pub fn distance_to_ground(&self, loc: &PieceLocation) -> i8 {
        loc.blocks().iter()
            .map(|&(x,y)| if y == 0 { 0 } else { (!self.cols[x as usize] << (64 - y)).leading_ones() as i8 })
            .min()
            .unwrap()
    }

    #[inline(always)]
    pub fn max_height(&self) -> i8 {
        64 - self.fold_or().leading_zeros() as i8
    }
}

fn clear_lines(col: &mut u64, mut lines: u64) {
    while lines != 0 {
        let i = lines.trailing_zeros();
        let mask = (1 << i) - 1;
        *col = *col & mask | *col >> 1 & !mask;
        lines &= !(1 << i);
        lines >>= 1;
    }
}