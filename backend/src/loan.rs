use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Loan {
    pub id: i32,
    pub book_id: i32,
    pub member_id: i32,
    pub borrowed_at: NaiveDateTime,
    pub due_at: NaiveDateTime,
    pub returned_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewLoan {
    pub book_id: i32,
    pub member_id: i32,
    pub due_date: String,
}
