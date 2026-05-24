use uuid::Uuid;
use std::collections::HashMap;
use crate::models::position::Position;
use crate::models::users::User;
use crate::models::request::PlaceOrderRequest;
use crate::models::fill::Fill;
use crate::models::orderbook::Orderbook;
use crate::models::order::{Order, OrderSide, OrderType};


pub struct Exchange{
    pub users: HashMap<Uuid,User> ,
    pub positions: HashMap<(Uuid,String), Position>,
    pub orderbooks: HashMap<String, Orderbook>,
    pub fills: Vec<Fill>,
}


//Validation phase 

impl Exchange{
    fn place_order(&mut self, request: PlaceOrderRequest) -> String{
      if !self.users.contains_key(&request.user_id){
        return "user not found".to_string()
      }
        if request.qty == 0{
          return "not enough qty".to_string();
        }
        

        if request.price.is_none() {
           return "not enough price".to_string();
        }

        let notional_value = request.qty as f64 *(request.price.unwrap());
        if request.leverage == 0{
            return "invalid leverage opted bro".to_string();
        }
        let required_collateral = notional_value / request.leverage as f64;
        let user = self.users.get_mut(&request.user_id).unwrap();
        
        if user.available_balance < required_collateral  {
            return "don't have enough balance ".to_string();
        }

        user.collateral_locked += required_collateral;
         user.available_balance -= required_collateral; 

        
         //creating an order

         let order = Order{
            user_id:request.user_id,    
            order_id:Uuid::new_v4(),
            side:request.side.clone(),
            market:request.market.clone(),
            price:request.price.unwrap(),
            qty:request.qty,
            time_stamp:request.time_stamp,
         };
         self.match_order(order);
          
          return "order accepted".to_string();

          
    }

    fn match_order(&mut self, mut order:Order) -> String{

        match order.side {
            OrderSide::Bid =>{
                //for bids i think first i have to create a variable containing all asks
                // first always i have to think according to the structure i have created,so
                // as the asks are in orderbook right now and we need the right orderbook everytime so first i have to connect to right orderbook everytime
                let orderbook = self.orderbooks.get_mut(&order.market).unwrap();
                let ask_prices = orderbook.asks.keys().cloned().collect();                //now i have to expose every order with bid i guess
                for ask_price in ask_prices{
                    //first handling the limit and market price thing
                    if order.order_type == OrderType::Limit && ask_price > order.price{
                        break;
                    }
                    //now accessing the real orders at each price level
                    let ask_queues = orderbook.asks.get_mut(&ask_price).unwrap();
                    //now accessing each order from the vecdeque
                     if let Some(maker_order) = ask_queues.front_mut().unwrap(){
                    let trade_qty = order.qty.min(maker_order.qty);
                    //now changing the states
                    order.qty -= trade_qty;
                    maker_order.qty -= trade_qty;

                    //pushing it is kinda recording your history
                    self.fills.push(Fill{
                        maker:maker_order.user_id,
                        taker:order.user_id,
                        qty:trade_qty,
                        price:ask_price,
                        market:order.market.clone(),

                    

                    });
                };
                    //now removing the qty from maker
                    if maker_order.qty == 0{
                        ask_queues.pop_front();
                    }//stop if taker is full
                    if order.qty == 0{
                        break;
                    }
                    
                    
                }

            }

            OrderSide::Ask =>{
                //for bids i think first i have to create a variable containing all asks
                // first always i have to think according to the structure i have created,so
                // as the asks are in orderbook right now and we need the right orderbook everytime so first i have to connect to right orderbook everytime
                let orderbook = self.orderbooks.get_mut(&order.market).unwrap();
                let bid_prices = orderbook.bids.keys().cloned().collect();                //now i have to expose every order with bid i guess
                for bid_price in bid_prices{
                    //first handling the limit and market price thing
                    if order.order_type == OrderType::Limit && bid_price < order.price{
                        break;
                    }
                    //now accessing the real orders at each price level
                    let bid_queues = orderbook.bids.get_mut(&bid_price).unwrap();
                    //now accessing each order from the vecdeque
                    if let Some(maker_order) = bid_queues.front_mut(){
                    let trade_qty = order.qty.min(maker_order.qty);
                    //now changing the states
                    order.qty -= trade_qty;
                    maker_order.qty -= trade_qty;

                    //pushing it is kinda recording your history
                    self.fills.push(Fill{
                        maker:maker_order.user_id,
                        taker:order.user_id,
                        qty:trade_qty,
                        price:bid_price,
                        market:order.market.clone(),
                    

                    

                    });
                };
                    //now removing the qty from maker
                    if maker_order.qty == 0{
                        bid_queues.pop_front();
                    }//stop if taker is full
                    if order.qty == 0{
                        break;
                    }
                    
                    
                }


            }
        }

        return "matched".to_string();

        if order.qty > 0 && order.order_type == OrderType::Limit{
            //orderbook is needed
            let orderbook = self.orderbooks.get_mut(&order.market).unwrap();

            match order.side{
               OrderSide::Bid => {
                    let bid_queues = orderbook.bids.entry(order.price).or_insert(VecDeque::new());
                    bid_queues.push_back(order);

                }

                OrderSide::Ask => {
                    let ask_queues = orderbook.asks.entry(order.price).or_insert(VecDeque::new());
                    ask_queues.push_back(order);

                }
            }
            
          }

    }
}
