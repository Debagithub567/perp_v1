use uuid::Uuid;

pub struct Fill{
pub maker: Uuid,
pub taker: Uuid,
pub qty: f64,
pub price: f64,
pub market:  String,

}