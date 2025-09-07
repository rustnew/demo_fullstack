use actix_cors::Cors;
use actix_web::{web, App, HttpResponse, HttpServer, Result};
use serde::Deserialize;
use sqlx::{PgPool, Row};
use std::env;

// ─── Modèle ───
#[derive(serde::Serialize, serde::Deserialize)]
struct Task {
    id: i32,
    title: String,
    completed: bool,
}

// ─── Routes ───
async fn get_tasks(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    let rows = sqlx::query("SELECT id, title, completed FROM tasks")
        .fetch_all(pool.as_ref())
        .await;

    match rows {
        Ok(rows) => {
            let tasks: Vec<Task> = rows
                .into_iter()
                .map(|row| Task {
                    id: row.try_get("id").unwrap(),
                    title: row.try_get("title").unwrap(),
                    completed: row.try_get("completed").unwrap(),
                })
                .collect();
            Ok(HttpResponse::Ok().json(tasks))
        }
        Err(_) => Ok(HttpResponse::InternalServerError().finish()),
    }
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

async fn create_task(
    pool: web::Data<PgPool>,
    new_task: web::Json<CreateTask>,
) -> Result<HttpResponse> {
    let row = sqlx::query(
        "INSERT INTO tasks (title, completed) VALUES ($1, false) RETURNING id, title, completed",
    )
    .bind(&new_task.title)
    .fetch_one(pool.as_ref())
    .await;

    match row {
        Ok(row) => {
            let task = Task {
                id: row.try_get("id").unwrap(),
                title: row.try_get("title").unwrap(),
                completed: row.try_get("completed").unwrap(),
            };
            Ok(HttpResponse::Ok().json(task))
        }
        Err(_) => Ok(HttpResponse::InternalServerError().finish()),
    }
}

// ─── Point d'entrée ───
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 🔑 Charger .env
    dotenv::dotenv().ok();

    // 🗄️ Charger DATABASE_URL
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env");

    // 🌐 Créer le pool de connexions
    let pool = PgPool::connect(&database_url)
        .await
        .expect("❌ Échec de la connexion à la base");

    // 🚀 Appliquer les migrations
    println!("📦 Appliquer les migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("❌ Échec des migrations");

    println!("✅ Migrations appliquées !");

    // 🚀 Démarrer le serveur
    println!("🚀 Serveur lancé sur http://127.0.0.1:8000");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin("http://127.0.0.1:3000")
            .allowed_origin("http://localhost:3000")
            .allowed_methods(vec!["GET", "POST"])
            .allowed_headers(vec![actix_web::http::header::CONTENT_TYPE]);

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .route("/api/tasks", web::get().to(get_tasks))
            .route("/api/tasks", web::post().to(create_task))
    })
    .bind("127.0.0.1:8000")?
    .run()
    .await
}