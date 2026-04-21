use diesel::prelude::*;
use diesel::result::{Error, QueryResult};
use diesel::sqlite::SqliteConnection;

use crate::models::{NewRustacean, Rustacean, UpdateRustacean};
use crate::schema::rustaceans;

pub struct RustaceanRepository;

impl RustaceanRepository {
    pub fn find_all(conn: &mut SqliteConnection, limit: i64) -> QueryResult<Vec<Rustacean>> {
        rustaceans::table
            .order(rustaceans::id.desc())
            .limit(limit)
            .load::<Rustacean>(conn)
    }

    pub fn find_by_id(conn: &mut SqliteConnection, id: i32) -> QueryResult<Rustacean> {
        rustaceans::table
            .filter(rustaceans::id.eq(id))
            .first::<Rustacean>(conn)
    }

    pub fn create(conn: &mut SqliteConnection, new: NewRustacean) -> QueryResult<Rustacean> {
        diesel::insert_into(rustaceans::table)
            .values(new)
            .returning(Rustacean::as_returning())
            .get_result(conn)
    }

    pub fn update(
        conn: &mut SqliteConnection,
        id: i32,
        changes: UpdateRustacean,
    ) -> QueryResult<Rustacean> {
        diesel::update(rustaceans::table)
            .filter(rustaceans::id.eq(id))
            .set(&changes)
            .returning(Rustacean::as_returning())
            .get_result(conn)
    }

    pub fn delete(conn: &mut SqliteConnection, id: i32) -> QueryResult<()> {
        let n = diesel::delete(rustaceans::table)
            .filter(rustaceans::id.eq(id))
            .execute(conn)?;
        if n == 0 {
            Err(Error::NotFound)
        } else {
            Ok(())
        }
    }
}
