#[macro_use] extern crate rocket;


mod auth;
mod models;
mod repositories;
mod schema;

use diesel::result::Error as DieselError;

use crate::repositories::RustaceanRepository;
use rocket::{
    fairing::AdHoc,
    http::Status,
    response::status,
    serde::json::{Json, Value, json},
    Build, Rocket,
};
use auth::BasicAuth;
use rocket_sync_db_pools::database;

use crate::models::{NewRustacean, Rustacean, UpdateRustacean};

#[database("sqlite")]
struct DbConn(diesel::SqliteConnection);

#[get("/rustaceans")]
async fn get_rustaceans(_auth: BasicAuth, db: DbConn) -> (Status, Value) {
    let result = db
        .run(|c| RustaceanRepository::find_all(c, 100))
        .await;

    match result {
        Ok(list) => (Status::Ok, json!(list)),
        Err(_) => (
            Status::InternalServerError,
            json!({ "error": "Terjadi kesalahan. Coba lagi nanti." }),
        ),
    }
}

#[get("/rustaceans/<id>")]
async fn get_rustacean(id: i32, _auth: BasicAuth, db: DbConn) -> (Status, Value) {
    let result = db
        .run(move |c| RustaceanRepository::find_by_id(c, id))
        .await;

    match result {
        Ok(rustacean) => (Status::Ok, json!(rustacean)),
        Err(DieselError::NotFound) => (
            Status::NotFound,
            json!({ "error": "Item tidak ditemukan." }),
        ),
        Err(_) => (
            Status::InternalServerError,
            json!({ "error": "Terjadi kesalahan. Coba lagi nanti." }),
        ),
    }
}

#[post("/rustaceans", format = "json", data = "<new_rustacean>")]
async fn create_rustacean(
    _auth: BasicAuth,
    db: DbConn,
    new_rustacean: Json<NewRustacean>,
) -> Result<status::Created<Json<Rustacean>>, (Status, Value)> {
    let new_rustacean = new_rustacean.into_inner();
    let result = db
        .run(move |c| RustaceanRepository::create(c, new_rustacean))
        .await;

    match result {
        Ok(row) => {
            let id = row.id.expect("database assigns id on insert");
            Ok(status::Created::new(format!("/rustaceans/{id}")).body(Json(row)))
        }
        Err(_) => Err((
            Status::UnprocessableEntity,
            json!({ "error": "Data tidak dapat diproses. Periksa input Anda." }),
        )),
    }
}



#[put("/rustaceans/<id>", format = "json", data = "<update_rustacean>")]
async fn update_rustacean(
    id: i32,
    _auth: BasicAuth,
    db: DbConn,
    update_rustacean: Json<UpdateRustacean>,
) -> (Status, Value) {
    let update_rustacean = update_rustacean.into_inner();
    let result = db
        .run(move |c| RustaceanRepository::update(c, id, update_rustacean))
        .await;

    match result {
        Ok(rustacean) => (Status::Ok, json!(rustacean)),
        Err(DieselError::NotFound) => (
            Status::NotFound,
            json!({ "error": "Item tidak ditemukan." }),
        ),
        Err(_) => (
            Status::InternalServerError,
            json!({ "error": "Terjadi kesalahan. Coba lagi nanti." }),
        ),
    }
}

#[delete("/rustaceans/<id>")]
async fn delete_rustacean(id: i32, _auth: BasicAuth, db: DbConn) -> (Status, Value) {
    let result = db
        .run(move |c| RustaceanRepository::delete(c, id))
        .await;

    match result {
        Ok(()) => (Status::NoContent, json!(null)),
        Err(DieselError::NotFound) => (
            Status::NotFound,
            json!({ "error": "Item tidak ditemukan." }),
        ),
        Err(_) => (
            Status::InternalServerError,
            json!({ "error": "Terjadi kesalahan. Coba lagi nanti." }),
        ),
    }
}

#[catch(404)]
fn not_found() -> (Status, Value) {
    (Status::NotFound, json!("Not found!"))
}

#[catch(422)]
fn unprocessable() -> (Status, Value) {
    (Status::UnprocessableEntity, json!("Invalid entity. Probably some missing fields?"))
}


async fn run_db_migrations(rocket: Rocket<Build>) -> Rocket<Build> {
    use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

    const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

    let conn = DbConn::get_one(&rocket)
        .await
        .expect("attach DbConn::fairing() before the migrations fairing");

    conn.run(|c| {
        c.run_pending_migrations(MIGRATIONS)
            .expect("failed to run database migrations");
    })
    .await;

    rocket
}


#[rocket::main]
async fn main() {
    let _ = rocket::build()
        .mount("/", routes![
            get_rustaceans,
            get_rustacean,
            create_rustacean,
            update_rustacean,
            delete_rustacean,
        ])
        .register("/", catchers![
            not_found,
            unprocessable,
        ])
        .attach(DbConn::fairing())
        .attach(AdHoc::on_ignite("diesel migrations", |rocket| async move {
            run_db_migrations(rocket).await
        }))
        .launch()
        .await;
}