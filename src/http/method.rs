use std::str::FromStr;

#[derive(Debug)]
pub enum Method {
            GET,
            POST,
            PUT,
            DELETE,
            HEAD,
            TRACE,
            PATCH,
            CONNECT,
            OPTIONS,
        }

impl FromStr for Method {
    type Err = MethodError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "GET" => Ok(Method::GET),
            "POST" => Ok(Method::POST),
            "PUT" => Ok(Method::PUT),
            "DELETE" => Ok(Method::DELETE),
            "HEAD" => Ok(Method::HEAD),
            "TRACE" => Ok(Method::TRACE),
            "PATCH" => Ok(Method::PATCH),
            "CONNECT" => Ok(Method::CONNECT),
            "OPTIONS" => Ok(Method::OPTIONS),
            _ => Err(MethodError),
        }
    }
}

pub struct MethodError;
