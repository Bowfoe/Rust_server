use super::{Method, Request, Response, StatusCode};
use crate::server::Handler;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub struct WebsiteHandler {
    public_path: String,
}

impl WebsiteHandler {
    pub fn new(public_path: String) -> Self {
        Self { public_path }
    }

    fn read_file(&self, file_path: &str) -> Option<String> {
        let public_path = match fs::canonicalize(&self.public_path) {
            Ok(path) => path,
            Err(_) => return None,
        };

        let mut relative_path = PathBuf::new();
        for component in Path::new(file_path.trim_start_matches(['/', '\\'])).components() {
            match component {
                Component::Normal(part) => relative_path.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
            }
        }

        let path = public_path.join(relative_path);
        match fs::canonicalize(&path) {
            Ok(canonical_path) => {
                if canonical_path.starts_with(&public_path) {
                    fs::read_to_string(canonical_path).ok()
                } else {
                    println!("Directory Traversal Attack Attempted: {}", file_path);
                    None
                }
            }
            Err(_) => None,
        }
    }
}

impl Handler for WebsiteHandler {
    fn handle_request(&mut self, request: &Request) -> Response {
        match request.method() {
            Method::GET => match request.path() {
                "/" => Response::new(StatusCode::Ok, self.read_file("index.html")),
                "/hello" => Response::new(StatusCode::Ok, self.read_file("hello.html")),
                path => match self.read_file(path) {
                    Some(contents) => Response::new(StatusCode::Ok, Some(contents)),
                    None => Response::new(StatusCode::NotFound, None),
                },
            },
            _ => Response::new(StatusCode::NotFound, None),
        }
    }
}