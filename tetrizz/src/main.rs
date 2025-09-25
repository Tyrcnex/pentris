use tetrizz::utils::{
    game::Game,
    data::{Piece, Board, Spin}
};
use tetrizz::movegen::movegen_piece;
use tetrizz::eval::Eval;
use rand::prelude::IndexedRandom;
use tetrizz::beam_search::search;

use rand::prelude::SliceRandom;

fn gen_queue(bags: u32) -> Vec<Piece> {
    let mut rng = rand::rng();
    let bag = [Piece::H00, Piece::H01, Piece::H02, Piece::H03, Piece::H04, Piece::H05, Piece::H06, Piece::H07, Piece::H08, Piece::H09, Piece::H10, Piece::H11, Piece::H12, Piece::H13, Piece::H14, Piece::H15, Piece::H16, Piece::H17, Piece::H18, Piece::H19, Piece::H20, Piece::H21, Piece::H22, Piece::H23, Piece::H24, Piece::H25, Piece::H26, Piece::H27, Piece::H28, Piece::H29, Piece::H30, Piece::H31, Piece::H32, Piece::H33, Piece::H34, Piece::H35, Piece::H36, Piece::H37, Piece::H38, Piece::H39, Piece::H40, Piece::H41, Piece::H42, Piece::H43, Piece::H44, Piece::H45, Piece::H46, Piece::H47, Piece::H48, Piece::H49, Piece::H50, Piece::H51, Piece::H52, Piece::H53, Piece::H54, Piece::H55, Piece::H56, Piece::H57, Piece::H58, Piece::H59];
    let mut queue: Vec<Piece> = vec![];
    for _ in 0..bags {
        let mut new_bag = bag.to_vec();
        new_bag.shuffle(&mut rng);
        queue.extend(new_bag);
    }
    queue
}

fn main() {
    let mut test_queue = gen_queue(600);
    let mut game = Game {
        board: Board { cols: [0; 10] },
        hold: None,
        b2b: 0,
        combo: 0,
        incoming_garbage: 0
    };
    // let eval = Eval::from( [174.43002, -325.76205, -335.0262, -97.70266, -272.09665, -458.56546, 431.0866, 86.45287, 185.27919, 479.2785, 0, 0]);
    // let eval = Eval::from([433.5547, -259.92825, -132.2589, 74.22109, -404.8564, -368.57013, -46.12086, -442.58813, 148.99275, -174.05194, 120.736694, -395.76767]);
    // let eval = Eval::from([471.32944, -364.61115, -320.9836, -105.76754, -193.23994, -116.91629, 28.294748, -437.91833, -361.43277, -35.899605, 296.29623, -259.59982]);
    // let eval = Eval::from([390.53317, -224.16591, -271.8491, 118.11494, -317.0234, -425.29306, 149.05305, -241.38957, -158.84796, -158.93582, 106.754684, -534.4406]);
    // let eval = Eval::from( [-497.39554, -119.789276, -328.18484, -208.7114, -183.07416, -412.50125, -114.39737, -292.2979, -131.73227, -127.332375, -41.257023, 499.51486]);
    let eval = Eval::from([-352.8952, -135.87048, -49.94169, -395.15378, -265.5776, -450.4982, 163.76747, 82.23882, 441.52695, -443.11896]);
    let mut lines_cleared: u64 = 0;
    for ii in 0..100000 {
        let loc = search(&game, test_queue.clone(), &eval, 15, 500, 0);




        let mut outstr: Vec<String> = vec![];
        for y in (0..20).rev() {
            let mut vstr = String::new();
            for x in 0..10 {
                vstr.push_str(
                    if (game.board.cols[x as usize] & (1 << y)) > 0 { "🟩" }
                    else if loc.blocks().iter().any(|(bx, by)| *bx == x && *by == y) {
                        if loc.spin != Spin::None { "🟨" }
                        else { "🟥" }
                    }
                    else { "⬜️" }
                );
            }
            outstr.push(vstr);
        }

        let mut queue5 = test_queue.clone();
        queue5.truncate(5);

        outstr[5]  += &format!("          b2b:              {:?}", game.b2b);
        outstr[6]  += &format!("          pieces placed:    {:?}", ii + 1);
        outstr[7]  += &format!("          lines cleared:    {:?}", lines_cleared);
        outstr[8]  += &format!("          board:            {:?}", game.board.cols);
        outstr[9]  += &format!("          queue (next 5):   {:?}", queue5);
        outstr[10]  += &format!("         hold piece:       {:?}", game.hold);
        
        outstr[12] += &format!("          placed piece:     {:?}", loc.piece);

        if ii % 1 == 0 {
            println!("\n\n\n\n\n\n\n\n{}", outstr.join("\n"));
        }







        let info = game.advance(test_queue[0], &loc);
        lines_cleared += info.lines_cleared as u64;
        if let Some(h) = game.hold {
            if h == loc.piece {
                game.hold = Some(test_queue[0]);
            }
        }

        test_queue.remove(0);

        if !game.can_spawn_piece(test_queue[0]) {
            break;
        }
    }
}