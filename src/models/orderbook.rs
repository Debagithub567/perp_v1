use std::collection::{BTreeMap,VecDeque};

pub struct Orderbook{
    bids:BTreeMap<f64, VecDeque<Order>>,
    asks:BTreeMap<f64, VecDeque<Order>>,
}
