# Rocket Todo Example

This example makes use of Postgres SQL database via `diesel` to store todo tasks.

- cargo new todo --bin
- add dependencies in Cargo.toml
  rocket = "0.5.1"
  diesel = { version = "2.2.0", features = ["postgres"] }
  dotenvy = "0.15"
- create .env file and set variable `DATABASE_URL = postgres://username:password@localhost/diesel_demo`
- open the powershell and run commands<br/>
  Set-ExecutionPolicy RemoteSigned -scope CurrentUser<br/>
  irm https://github.com/diesel-rs/diesel/releases/latest/download/diesel_cli-installer.ps1 | iex
- cargo install diesel_cli
- in cmd, run commands:<br>
  `diesel setup`<br>
  `diesel migration generate create_posts`<br>

  Diesel CLI will create two empty files for us in the required structure. You’ll see output that looks something like this:<br>
  Creating migrations/20160815133237_create_posts/up.sql<br>
  Creating migrations/20160815133237_create_posts/down.sql<br>

  Next, we'll write the SQL for migrations:<br>
  up.sql<br>
  CREATE TABLE posts (<br>
  id SERIAL PRIMARY KEY,<br>
  title VARCHAR NOT NULL,<br>
  body TEXT NOT NULL,<br>
  published BOOLEAN NOT NULL DEFAULT FALSE<br>
  )<br>
  `diesel migration run`<br>
  schema.rs<br>
  diesel::table! {<br>
  posts (id) {<br>
  id -> Int4,<br>
  title -> Varchar,<br>
  body -> Text,<br>
  published -> Bool,<br>
  }<br>
  }<br>
