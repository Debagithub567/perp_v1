pub struct Order {
    pub user_id: Uuid,
    pub order_id: Uuid,
    pub side: OrderSide,
    pub market: String,
    pub price:u64,
    pub qty: f64,
    pub time_stamp: f64,
    pub order_type:OrderType,

}