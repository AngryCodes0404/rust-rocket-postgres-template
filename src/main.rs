#[macro_use]
extern crate rocket;

use rocket::fs::{FileServer, relative};
use rocket::serde::{Deserialize, Serialize};

use rocket_db_pools::Database;
use rocket_db_pools::diesel::{Insertable, PgPool, Queryable};

#[derive(Database)]
#[database("diesel_postgres")]
struct Db(PgPool);

#[derive(Debug, Deserialize, Serialize, Queryable, Insertable)]
#[serde(crate = "rocket::serde")]
#[diesel(table_name = posts)]
struct Post {
    #[serde(skip_deserializing)]
    id: Option<i64>,
    title: String,
    body: String,
    #[serde(skip_deserializing)]
    published: bool,
}

diesel::table! {
    posts (id) {
        id -> Nullable<BigInt>,
        title -> Varchar,
        body -> Text,
        published -> Bool,
    }
}

#[get("/")]
fn index() -> &'static str {
    "Hello, world"
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/public", FileServer::from(relative!("static")))
        .mount("/", routes![index])
}
