#![allow(dead_code, unused_variables)]

use auth_utils::models::Credentials;
use database::{ connect_to_database, Status};

pub mod database;
pub mod auth_utils;

pub fn authenticate(cred: Credentials) {
    if let Status::Connected = connect_to_database() {
        auth_utils::login(cred);
    }
}
