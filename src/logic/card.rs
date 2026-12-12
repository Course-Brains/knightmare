#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum CardId {}
impl CardId {
    pub const fn name(&self) -> &'static str {
        match self {
            _ => todo!(),
        }
    }
    pub const fn cast_time(&self) -> &'static str {
        match self {
            _ => todo!(),
        }
    }
}

// For now doesn't include casting on opponent's turn
pub enum CastTime {
    PreMove,
    ReplaceMove,
    PostMove,
}
