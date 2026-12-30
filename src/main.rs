use axum::{
    Form, Router,
    extract::{Path, State},
    response::Redirect,
    routing::{get, post},
};
use maud::{DOCTYPE, Html, html};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

use crate::{
    codes::data_matrix_svg,
    error::{Error, Fallible, Result},
};

mod codes;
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

async fn labels(State(db): State<SqlitePool>) -> Result<Html> {
    let plants: Vec<Plant> = sqlx::query_as("SELECT id, name FROM plants ORDER BY id")
        .fetch_all(&db)
        .await?;

    Ok(layout(
        "Labels",
        html! {
            link rel="stylesheet" href="/static/labels.css";
            button.no-print onclick="print()" { "Print" }
            div.labels {
                @for plant in &plants {
                    div.label {
                        (data_matrix_svg(plant.id))
                        (plant.id) " " (plant.name)
                    }
                }
            }
        },
    ))
}

async fn index(State(db): State<SqlitePool>) -> Result<Html> {
    let plants: Vec<Plant> = sqlx::query_as("SELECT id, name FROM plants ORDER BY id DESC")
        .fetch_all(&db)
        .await?;

    Ok(layout(
        "Plant-Base(d)",
        html! {
            main {
                section.hero {
                    header {
                        h1 { "Plant-Base(d)" }
                        a href="/labels" { "Print labels" }
                    }
                    // hidden until the camera delivers a picture
                    video #camera playsinline muted hidden onloadedmetadata="this.hidden = false" {}
                    button #start_camera { "Scan a label" }
                    script type="module" src="/camera.js" defer {}
                }

                form.add method="post" action="/plants" {
                    input name="name" placeholder="Name of a new plant" aria-label="Name of a new plant" required;
                    button { "Add" }
                }

                @if plants.is_empty() {
                    p.empty { "No plants yet. Add your first one above." }
                } @else {
                    ul.plants {
                        @for plant in &plants {
                            li {
                                a href={ "/plants/" (plant.id) } {
                                    (plant.name)
                                    span.id { "#" (plant.id) }
                                }
                                form method="post" action={ "/plants/" (plant.id) "/delete" }
                                    onsubmit="return confirm('Delete this plant?')"
                                {
                                    button.danger { "Delete" }
                                }
                            }
                        }
                    }
                }
            }
        },
    ))
}

async fn water(State(db): State<SqlitePool>, Path(id): Path<i64>) -> Result<Redirect> {
    sqlx::query("INSERT INTO waterings (plant_id) VALUES (?)")
        .bind(id)
        .execute(&db)
        .await?;
    Ok(Redirect::to(&format!("/plants/{id}")))
}

async fn rename(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
    Form(new): Form<NewPlant>,
) -> Result<Redirect> {
    sqlx::query("UPDATE plants SET name = ? WHERE id = ?")
        .bind(new.name)
        .bind(id)
        .execute(&db)
        .await?;

    Ok(Redirect::to(&format!("/plants/{id}")))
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

fn layout(title: &str, content: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href="/static/style.css";
            }
            body { (content) }
        }
    }
}

async fn plant(State(db): State<SqlitePool>, Path(id): Path<i64>) -> Result<Html> {
    let plant: Plant = sqlx::query_as("SELECT id, name FROM plants WHERE id = ?")
        .bind(id)
        .fetch_optional(&db)
        .await?
        .ok_or(Error::NotFound)?;

    let days: Option<i64> = sqlx::query_scalar(
        "SELECT CAST(julianday('now', 'localtime', 'start of day')
                   - julianday(MAX(watered_at), 'localtime', 'start of day') AS INTEGER)
         FROM waterings WHERE plant_id = ?",
    )
    .bind(id)
    .fetch_one(&db)
    .await?;

    Ok(layout(
        &plant.name,
        html! {
            main {
                a href="/" { "← All plants" }
                article.plant {
                    (data_matrix_svg(plant.id))
                    div.sideset {
                        form.title method="post" action={ "/plants/" (plant.id) "/rename" } {
                            h1 {
                                input name="name" value=(plant.name) aria-label="Plant name"
                                    required onchange="this.form.requestSubmit()";
                            }
                        }
                        form method="post" action={ "/plants/" (plant.id) "/water" } {
                            button { "Log Water" }
                        }
                    }
                    p { "Label ID: " (plant.id) }
                    p { (format_watered_days_ago(days)) }
                    form method="post" action={ "/plants/" (plant.id) "/delete" }
                        onsubmit="return confirm('Delete this plant?')" {
                        button.danger { "Delete" }
                    }
                }
            }
        },
    ))
}

fn format_watered_days_ago(days: Option<i64>) -> String {
    let ago = |n: i64, unit: &str| {
        let s = if n == 1 { "" } else { "s" };
        format!("Watered {n} {unit}{s} ago")
    };

    match days {
        None => "Never watered".into(),
        Some(..=0) => "Just watered".into(),
        Some(d @ 1..=13) => ago(d, "day"),
        Some(d @ 14..=59) => ago(d / 7, "week"),
        Some(d) => ago(d / 30, "month"),
    }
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
        .route("/plants/{id}", get(plant))
        .route("/plants/{id}/rename", post(rename))
        .route("/plants/{id}/water", post(water))
        .route("/labels", get(labels))
        .route(
            "/camera.js",
            get(|| async {
                (
                    [(axum::http::header::CONTENT_TYPE, "text/javascript")],
                    include_str!("camera.js"),
                )
            }),
        )
        .nest_service("/static", tower_http::services::ServeDir::new("static"))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
