use uuid:: Uuid;


pub struct Users{
    user_id: Uuid,
    available_balance: f64,
    collateral_locked: f64,
}