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

#[rocket::async_trait]
impl Authenticator for BasicAuth {
    async fn authenticate<'r>(
        &self,
        user: User,
        db_repo: &Arc<dyn UserRepo>,
    ) -> Result<AuthResponse, status::Custom<String>> {
        // Retrieve user from database
        let stored_user = match db_repo.get_user(&user.email).await {
            Ok(user) => user,
            Err(e) => {
                return Err(status::Custom(
                    Status::NotFound,
                    format!("Error logging in: {}", e),
                ))
            }
        };

        // verify password
        if !stored_user.verify_password(&user.password) {
            return Err(status::Custom(
                Status::Unauthorized,
                "Invalid password!".to_string(),
            ));
        }

        // encode email / password in Base64
        let credentials = format!("{}:{}", user.email, user.password);
        let encoded_credentials = BASE64_STANDARD.encode(credentials);

        // create and return AuthResponse
        let response = AuthResponse {
            status: Status::Ok,
            message: format!("Welcome back, {}!", user.email),
            auth_header: format!("Basic {}", encoded_credentials),
        };

        return Ok(response);
    }

    async fn verify<'r>(&self, request: &'r Request<'_>) -> Result<User, AuthError> {
        // extract the auth header from request
        let auth_header = match request.headers().get_one("Authorization") {
            Some(header) => header,
            None => {
                info!("No Auth header found.");
                return Err(AuthError::MissingAuthHeader);
            }
        };

        // split auth header into parts
        let auth_parts: Vec<&str> = auth_header.split_whitespace().collect();
        if auth_parts.len() != 2 {
            info!("Authorization header is not in the correct format.");
            return Err(AuthError::MissingAuthHeader);
        }

        // decode base64 encoded auth header
        let binding = BASE64_STANDARD
            .decode(auth_parts[1])
            .unwrap()
            .iter()
            .map(|&c| c as char)
            .collect::<String>();
        let user_pass: Vec<&str> = binding.split(':').collect();

        // ensure auth header has user/pass
        if user_pass.len() != 2 {
            info!("Authorization header does not contain a username and password.");
            return Err(AuthError::InvalidData);
        }

        // create user struct from auth header
        let user = User {
            email: user_pass[0].to_string(),
            password: user_pass[1].to_string(),
        };

        let db_repo = match request.rocket().state::<Arc<dyn UserRepo>>() {
            Some(repo) => repo,
            None => {
                info!("No UserRepo found in request state.");
                return Err(AuthError::InternalServerError);
            }
        };

        // check if user exists in the database
        let db_user = match db_repo.get_user(&user.email).await {
            Ok(user) => user,
            Err(_) => {
                info!("Could not find user in database.");
                return Err(AuthError::Unauthorized);
            }
        };

        // verify the password
        if !db_user.verify_password(&user.password) {
            info!("Password does not match.");
            return Err(AuthError::Unauthorized);
        }

        Ok(user)
    }
}