use actix_ws::{Message, Session};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebRTCMessage {
    #[serde(rename = "join")]
    Join { room_id: String },
    
    #[serde(rename = "offer")]
    Offer { 
        room_id: String,
        offer: serde_json::Value 
    },
    
    #[serde(rename = "answer")]
    Answer { 
        room_id: String,
        answer: serde_json::Value 
    },
    
    #[serde(rename = "ice-candidate")]
    IceCandidate { 
        room_id: String,
        candidate: serde_json::Value 
    },
    
    #[serde(rename = "leave")]
    Leave { room_id: String },
    
    #[serde(rename = "error")]
    Error { message: String },
    
    #[serde(rename = "room-full")]
    RoomFull,
    
    // CAMBIO: Este mensaje es una simple notificación, no necesita datos.
    #[serde(rename = "user-joined")]
    UserJoined, // Ya no tiene { user_id: String }
    
    #[serde(rename = "user-left")]
    UserLeft { user_id: String },
}

pub struct User {
    pub id: Uuid,
    pub room_id: Option<String>,
    pub session: Session,
}

impl User {
    pub fn new(session: Session) -> Self {
        Self {
            id: Uuid::new_v4(),
            room_id: None,
            session
        }
    }
}