use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use std::sync::Arc;
use tokio::sync::Mutex;

mod models;
mod handlers;
mod room_manager;

use handlers::{websocket_handler, health_check};
use room_manager::RoomManager;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    let room_manager = Arc::new(Mutex::new(RoomManager::new()));
    
    println!("🚀 Servidor WebRTC iniciando en http://127.0.0.1:8080");
    
    HttpServer::new(move || {
        let cors = Cors::default()
            // .allowed_origin("http://localhost:4200")
            .allow_any_origin()
            .allowed_methods(vec!["GET", "POST"])
            .allowed_headers(vec!["content-type", "authorization"])
            .supports_credentials()
            .max_age(3600);
            
        App::new()
            .app_data(web::Data::new(room_manager.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .route("/health", web::get().to(health_check))
            .route("/ws", web::get().to(websocket_handler))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}