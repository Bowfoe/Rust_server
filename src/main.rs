#![allow(dead_code)]
// to do header method controls for response and request!
// apply multithreads!
use crate::http::website_handler::WebsiteHandler;
use crate::server::Server;
use std::env;

mod http;
mod server;

fn main() {
    let default_path = format!("{}/src/public", env!("CARGO_MANIFEST_DIR"));
    let public_path = env::var("PUBLIC_PATH").unwrap_or(default_path);
    println!("public path: {}", public_path);
    let server = Server::new("127.0.0.1:8080".to_string());
    server.run(WebsiteHandler::new(public_path));
}