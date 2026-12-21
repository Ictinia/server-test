use rocket::response::{self, status, Responder, Response};
use std::sync::Arc;
use base64::prelude::*;
use log::info;
use rocket::http::{Header, Status};
use rocket::request::{FromRequest, Outcome};
use rocket::response::{self, status, Responder, Response};
use rocket::Request;
use std::io::Cursor;
use std::sync::Arc;

//arc lets multiple threads share ownership of data of same heap data
//rocket is basic web framework

use crate::models::User;
use crate::repository::UserRepo;

pub struct BasicAuth;

#[derive(Debug)]
pub struct AuthError {
    MissingAuthHeader,
    InvalidData,
    Unauthorized,
    MissingAuthStrategy,
    InternalServerError,
}

pub struct AuthResponse {
    pub status: Status,
    pub message: String,
    pub auth_header: String,
}

//responder for client
impl<'r, 'o, 'r> Responder<'r, 'o> for AuthResponse {
    fn respond_to(self, _: &'r Request<'_>) -> response::Result<'o> {
        let response = Response::build()
            .status(self.status)
            .header(Header::new("Authorization", self.auth_header))
            .sized_body(None, Cursor::new(self.message))
            .finalize();
        Ok(response)
    }
}

#[async_trait]
pub trait Authenthicator: Send + Sync {
    //authenticate and then return response with headers
    async fn authenticate<'r>(
        &self,
        user: User,
        db_repo: &Arc<dyn UserRepo>,
    )-> Result<AuthResponse, AuthError>;

    async fn verify<'r>(&self, request: &'r Request<'_>) -> Result<User, AuthError>;
}