use axum::{
    Form, Router,
    extract::{Path, State},
    response::Redirect,
    routing::{get, post},
};
use maud::{DOCTYPE, Html, html};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

use crate::error::{Fallible, Result};

mod error;

#[derive(sqlx::FromRow)]
struct Plant {
    id: i64,
    name: String,
}

#[derive(serde::Deserialize)]
struct NewPlant {
    name: String,
}

async fn index(State(db): State<SqlitePool>) -> Result<Html> {
    let plants: Vec<Plant> = sqlx::query_as("SELECT id, name FROM plants ORDER BY id DESC")
        .fetch_all(&db)
        .await?;

    Ok(html! {
        (DOCTYPE)
        html lang="en" {
            head { meta charset="utf-8"; title { "Plant-Base(d)" } }
            body {
                h1 { "Plant-Base(d)" }
                form method="post" action="/plants" {
                    input name="name" required;
                    button { "Add" }
                }
                ul {
                    @for plant in &plants {
                        li {
                            (plant.name)
                                form method="post" action={ "/plants/" (plant.id) "/delete" } {
                                    button { "Delete" }
                                }
                        }
                    }
                }
            }
        }
    })
}

async fn create(State(db): State<SqlitePool>, Form(new): Form<NewPlant>) -> Result<Redirect> {
    sqlx::query("INSERT INTO plants (name) VALUES (?)")
        .bind(new.name)
        .execute(&db)
        .await?;
    Ok(Redirect::to("/"))
}

async fn delete(State(db): State<SqlitePool>, Path(id): Path<i64>) -> Result<Redirect> {
    sqlx::query("DELETE FROM plants WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await?;
    Ok(Redirect::to("/"))
}

#[tokio::main]
async fn main() -> Fallible {
    let options = SqliteConnectOptions::new()
        .filename("app.db")
        .create_if_missing(true);
    let db = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&db).await?;

    let app = Router::new()
        .route("/", get(index))
        .route("/plants", post(create))
        .route("/plants/{id}/delete", post(delete))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
