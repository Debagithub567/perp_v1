pub enum OrderSide{
    Bid,
    Ask,
    
}

pub enum OrderType{
    Market,
    Limit,
}

pub struct PlaceOrderRequest{
    pub user_id: Uuid,
    pub market: String,
    pub side: OrderSide,
    pub qty: u64,
    pub leverage: u64,
    pub price: Some<f64>,
    pub order_type: OrderType,
}

