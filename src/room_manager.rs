use crate::models::{User, WebRTCMessage};
use actix_ws::Message;
use std::collections::HashMap;
use uuid::Uuid;

pub struct RoomManager {
    users: HashMap<Uuid, User>,
    rooms: HashMap<String, Vec<Uuid>>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
            rooms: HashMap::new(),
        }
    }
    
    pub fn add_user(&mut self, user: User) -> Uuid {
        // Si llega aca
        let user_id = user.id;
        // dbg!("Se llamo a la funcion add_user... {}", user_id);
        self.users.insert(user_id, user);
        user_id
    }
    
    pub async fn remove_user(&mut self, user_id: &Uuid) {
        // dbg!("Se llamo a la funcion remove_user...");
        if let Some(user) = self.users.remove(user_id) {
            if let Some(room_id) = &user.room_id {
                self.leave_room(user_id, room_id).await;
            }
        }
    }
    
    pub async fn join_room(&mut self, user_id: &Uuid, room_id: &str) -> Result<(), String> {
        // Tambien llega aca
        // dbg!("Se llamo a la funcion join_room... user_id: {} room_id: {}", user_id, room_id);
        let room_users = self.rooms.entry(room_id.to_string()).or_default();
        
        if room_users.len() >= 2 {
            if room_users.contains(user_id) {
                return Ok(());
            }
            return Err("Room is full".to_string());
        }
        
        // Verificar que el usuario existe antes de continuar
        if !self.users.contains_key(user_id) {
            return Err("User not found".to_string());
        }
        
        // Fase 1: Recopilar los IDs de usuarios existentes
        let existing_user_ids: Vec<Uuid> = room_users.clone();
        
        
        // Fase 2: Notificar a los usuarios existentes
        let msg_json = serde_json::to_string(&WebRTCMessage::UserJoined).unwrap();
        for existing_user_id in existing_user_ids {
            // dbg!(existing_user_id);
            // Si existe el usuario!
            if let Some(existing_user) = self.users.get_mut(&existing_user_id) {
                let _ = match existing_user.session.text(msg_json.clone()).await {
                    Ok(_) => println!("✅ Mensaje enviado exitosamente"),
                    Err(e) => println!("❌ Error enviando mensaje: {:?}", e),
                };
                // println!("Se envio el mensaje user-joined");
            }
        }
        
        // Fase 3: Actualizar el usuario actual
        if let Some(user) = self.users.get_mut(user_id) {
            user.room_id = Some(room_id.to_string());
            if !room_users.contains(user_id) {
                room_users.push(*user_id);
                // Se identificaron a los dos usuarios
            }
            Ok(())
        } else {
            Err("User not found".to_string())
        }
    }
    
    pub async fn leave_room(&mut self, user_id: &Uuid, room_id: &str) {
        dbg!("Se llamo a la funcion leave room...");
        let mut notify_user_ids = None;
        if let Some(room_users) = self.rooms.get_mut(room_id) {
            room_users.retain(|&id| id != *user_id);

            // Collect user IDs to notify after mutable borrow ends
            notify_user_ids = Some(room_users.clone());

            // Eliminar sala si está vacía
            if room_users.is_empty() {
                self.rooms.remove(room_id);
            }
        }

        if let Some(user) = self.users.get_mut(user_id) {
            user.room_id = None;
        }

        // Notificar a otros usuarios usando sus senders
        if let Some(user_ids) = notify_user_ids {
            for notify_id in user_ids {
                if notify_id != *user_id {
                    if let Some(user) = self.users.get_mut(&notify_id) {
                        let msg_json = serde_json::to_string(&WebRTCMessage::UserLeft {
                            user_id: user_id.to_string(),
                        }).unwrap();
                        let _ = match user.session.text(msg_json.clone()).await{
                            Ok(_) => println!("✅ Mensaje enviado exitosamente"),
                            Err(e) => println!("❌ Error enviando mensaje: {:?}", e),
                        };
                    }
                }
            }
        }
    }
    
    // Método interno para broadcast usando las sessions de los usuarios
    async fn broadcast_to_room_internal(&mut self, room_id: &str, message: &WebRTCMessage, exclude_user: Option<Uuid>) {
        dbg!("Se llamo a la funcion broadcast_to_room_internal...");
        if let Some(room_users) = self.rooms.get(room_id).cloned() {
            let msg_json = serde_json::to_string(message).unwrap();
            
            for user_id in room_users {
                if let Some(excluded) = exclude_user {
                    if user_id == excluded {
                        continue;
                    }
                }
                
                if let Some(user) = self.users.get_mut(&user_id) {
                    let _ = match user.session.text(msg_json.clone()).await{
                        Ok(_) => println!("✅ Mensaje enviado exitosamente"),
                        Err(e) => println!("❌ Error enviando mensaje: {:?}", e),
                    };
                }
            }
        }
    }
    
    // Método público para cuando tienes acceso directo a la session
    pub async fn send_to_session(message: &WebRTCMessage, session: &mut actix_ws::Session) {
        let msg_json = serde_json::to_string(message).unwrap();
        let _ = match session.text(msg_json).await {
            Ok(_) => println!("✅ Mensaje enviado exitosamente"),
            Err(e) => println!("❌ Error enviando mensaje: {:?}", e),
        };
    }
    
    // Método para reenviar mensajes entre usuarios en una sala
    pub async fn forward_message(&mut self, from_user: &Uuid, room_id: &str, message: &WebRTCMessage) {
        dbg!("Se llamo a la funcion forward_message...");
        self.broadcast_to_room_internal(room_id, message, Some(*from_user)).await;
    }
    
    pub fn get_user_room(&self, user_id: &Uuid) -> Option<String> {
        self.users.get(user_id)?.room_id.clone()
    }
    
    // Obtener lista de usuarios en una sala
    pub fn get_room_users(&self, room_id: &str) -> Vec<Uuid> {
        self.rooms.get(room_id).cloned().unwrap_or_default()
    }
    
    // Verificar si una sala existe y tiene espacio
    pub fn can_join_room(&self, room_id: &str) -> bool {
        self.rooms.get(room_id).map_or(true, |users| users.len() < 2)
    }
}