use tetrizz::movegen::movegen_piece;
use tetrizz::utils::{data::*, game::*};

fn main() {
    let game = Game {
        board: Board { cols: [5,1,0,1,7,7,7,7,7,7] },
        hold: None,
        b2b: 0,
        combo: 0,
        incoming_garbage: 0
    };
    // println!("{:?}", movegen_piece(&game.board, Piece::T5, true));
}