use crate::models::{User, WebRTCMessage};
use crate::room_manager::RoomManager;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use actix_ws::{Message, MessageStream};
use std::sync::Arc;
use tokio::sync::Mutex;
use futures_util::StreamExt;

pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "webrtc-signaling-server"
    })))
}

pub async fn websocket_handler(
    req: HttpRequest,
    stream: web::Payload,
    room_manager: web::Data<Arc<Mutex<RoomManager>>>,
) -> Result<HttpResponse> {
    let (response, session, stream) = actix_ws::handle(&req, stream)?;
    
    let room_manager = room_manager.get_ref().clone();
    
    actix_web::rt::spawn(async move {
        // dbg!("Se llamo al handler...");
        handle_websocket(session, stream, room_manager).await;
    });
    
    Ok(response)
}

async fn handle_websocket(
    mut session: actix_ws::Session,
    mut stream: MessageStream,
    room_manager: Arc<Mutex<RoomManager>>,
) {
    let user = User::new(session.clone());
    let user_id = {
        let mut rm = room_manager.lock().await;
        rm.add_user(user)
    };
    
    
    while let Some(msg) = stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Ok(webrtc_msg) = serde_json::from_str::<WebRTCMessage>(&text) {
                    handle_webrtc_message(&user_id, webrtc_msg.clone(), &room_manager, &mut session).await;
                    // dbg!("Se esta llamando al handler webrtc_message con el mensaje", webrtc_msg);
                }
            }
            Ok(Message::Close(_)) => {
                break;
            }
            _ => {}
        }
    }
    
    // Limpiar usuario al desconectar
    let mut rm = room_manager.lock().await;
    rm.remove_user(&user_id).await;
    log::info!("Usuario desconectado: {}", user_id);
}

async fn handle_webrtc_message(
    user_id: &uuid::Uuid,
    message: WebRTCMessage,
    room_manager: &Arc<Mutex<RoomManager>>,
    session: &mut actix_ws::Session,
) {
    let mut rm = room_manager.lock().await;
    
    match message {
        WebRTCMessage::Join { room_id } => {
            match rm.join_room(user_id, &room_id).await {
                Ok(_) => {
                    // dbg!("Usuario se unió a la sala", user_id, room_id);
                }
                Err(_) => {
                    let error_msg = serde_json::to_string(&WebRTCMessage::RoomFull).unwrap();
                    let _ = session.text(error_msg).await;
                }
            }
        }
        
        WebRTCMessage::Offer { room_id, offer } => {
            rm.forward_message(user_id, &room_id, &WebRTCMessage::Offer { room_id: room_id.clone(), offer }).await;
        }
        
        WebRTCMessage::Answer { room_id, answer } => {
            rm.forward_message(user_id, &room_id, &WebRTCMessage::Answer { room_id: room_id.clone(), answer }).await;
        }
        
        WebRTCMessage::IceCandidate { room_id, candidate } => {
            rm.forward_message(user_id, &room_id, &WebRTCMessage::IceCandidate { room_id: room_id.clone(), candidate }).await;
        }
        
        WebRTCMessage::Leave { room_id } => {
            rm.leave_room(user_id, &room_id).await;
        }
        
        _ => {}
    }
}