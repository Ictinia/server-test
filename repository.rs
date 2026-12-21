use crate::models::User;    
use async_trait::async_trait;
use std::{collections::HashMap, sync::RwLock};
use once_cell::sync::Lazy;

//web servers inherently multi-threaded, need marker traits for all objects shared in state

//https://docs.rs/async-trait/latest/async_trait/
#[async_trait]

//trait needs send + sync marker to tell compiler how to behave
pub trait UserRepo: Send + Sync {
    async fn add_user(&self, user: User) -> Result<(), String>;
    async fn get_user(&self, email: &str) -> Result<User, String>;
    async fn user_exists(&self, email: &str) -> bool;
}

//in-memory user repo
pub struct InMemoryUserRepo {
    users: Lazy<RwLock<HashMap<String, User>>>,
}

impl InMemoryUserRepo {
    pub fn new() -> Self {
        Self {
            users: Lazy::new(|| RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl UserRepo for InMemoryUserRepo {
    async fn add_user(&self, user: User) -> Result<(), String> {
        let mut users = self.users.write().unwrap();
        if users.contains_key(&user.email) {
            return Err(format!("User with email {} already exists!", user.email));
        }
        users.insert(user.email.clone(), user);
        Ok(())
    }
    async fn get_user(&self, email: &str) -> Result<User, String> {
        let users = self.users.read().unwrap();
        users.get(email).cloned().ok_or("User not found".into())
    }
    async fn user_exists(&self, email: &str) -> bool {
        let users = self.users.read().unwrap();
        users.contains_key(email)
    }
}