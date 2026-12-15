use std::fmt::{Display,Formatter, Result as FmtResult}

#[derive(Copy,Clone,Debug)]
pub enum StatusCode {
    Ok = 200,
    BadRequest = 400,
    NotFound = 404,
    Redirect = 307,
    Forbidden = 401,
}

impl StatusCode {
    pub fn reason_phrase(&self) -> &str {
        match self {
            Self::Ok => "Ok",
            Self::Badrequest => "Bad Request",
            Self::NotFound => "Not Found",
            Self::Redirect => "Redirect",
            Self::Forbidden => "Forbidden",
        }
    }
}

impl Display for StatusCode {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        write!(f, "{}", *self as u16)
    }
}