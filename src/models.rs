use chrono::NaiveDateTime;
use diesel::{AsChangeset, Insertable, Queryable, Selectable};
use rocket::serde;

use crate::schema::rustaceans;

#[derive(serde::Serialize, Debug, Clone, Queryable, Selectable)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = rustaceans)]
pub struct Rustacean {
    pub id: Option<i32>,
    pub name: String,
    pub email: String,
    pub created_at: NaiveDateTime,
}

#[derive(serde::Deserialize, Debug, Clone, Insertable)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = rustaceans)]
pub struct NewRustacean {
    pub name: String,
    pub email: String,
}

#[derive(serde::Deserialize, Debug, Clone, AsChangeset)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = rustaceans)]
pub struct UpdateRustacean {
    pub name: Option<String>,
    pub email: Option<String>,
}