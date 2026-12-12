#![macro_use]

use super::board::Board;
use super::piece::Piece;

board_effects!(test = Test);
piece_effects!(test = Test);

////////////////////
// INTERNAL STUFF //
////////////////////

macro_rules! board_effects {
    ($($name:ident = $type:ident),*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub struct BoardEffectTracker {
            $($name: bool),*
        }
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub enum BoardEffectID {
            // Remember, if nothing is specified then the first one is zero and the rest are 1+prev
            $($type),*
        }
        impl BoardEffectTracker {
            pub const fn new() -> Self {
                Self { $($name: false),* }
            }
            pub const fn add(&mut self, effect: BoardEffectID) {
                match effect {
                    $(BoardEffectID::$type => self.$name = true),*
                }
            }
        }
    };
}
use board_effects;

macro_rules! piece_effects {
    ($($name:ident = $type:ident),*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub struct PieceEffectTracker {
            $($name: bool),*
        }
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub enum PieceEffectID {
            $($type),*
        }
        impl PieceEffectTracker {
            pub const fn new() -> Self {
                Self { $($name: false),* }
            }
            pub const fn add(&mut self, effect: PieceEffectID) {
                match effect {
                    $(PieceEffectID::$type => self.$name = true),*
                }
            }
        }
    };
}
use piece_effects;
