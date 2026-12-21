use serde::{Deserialize, Serialize};

//serde implements deserialize and serialize so I can have json and toml
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub email: String,
    pub password: String,
}

impl User {
    pub fn hash_password(&mut self) -> String {
        //bcrpypt is password hashing in rust, default cost is 12
        //https://docs.rs/bcrypt/latest/bcrypt/
        self.password = bcrypt::hash(&self.password, bcrypt::DEFAULT_COST).unwrap();
    }
        //bcrypt has built in hash verification
    pub fn verify_password(&self, pass: &str) -> bool {
        bcrypt::verify(pass, &self.password).unwrap()
    }
}