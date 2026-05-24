pub enum PositionSide{
    Long,
    Short,
}

pub struct Position{
pub side: PositionSide,
pub entry_price: f64,
pub qty: f64,
}