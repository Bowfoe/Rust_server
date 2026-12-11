use std::convert::TryFrom;
use super::method::Method;

    pub struct Request {
        path: String,
        query_string: Option<String>,
        method: super::method::Method,
        }

    
    impl TryFrom<&[u8]> for Request {
        type Error = String;
        //GET /search=page?name=abc HTTP/1.1\r\n

        fn try_from(buf: &[u8]) -> Result<Self, Self::Error> {
            unimplemented!()
        }
    }
        
