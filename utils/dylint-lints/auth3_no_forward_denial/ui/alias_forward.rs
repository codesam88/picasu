// KNOWN LIMIT: `Forward` reached through a type alias of a `request::Outcome`
// enum is not detected. Pinned so the gap is visible; see the README.
pub mod request {
    pub enum Outcome<S, E> {
        Success(S),
        Error((u16, E)),
        Forward(u16),
    }

    pub trait FromRequest: Sized {
        type Error;
        fn from_request(token: &str) -> Outcome<Self, Self::Error>;
    }
}

pub struct Guard;

impl request::FromRequest for Guard {
    type Error = String;
    fn from_request(token: &str) -> request::Outcome<Self, Self::Error> {
        if token.is_empty() {
            type Alias = request::Outcome<Guard, String>;
            return Alias::Forward(401);
        }
        request::Outcome::Success(Guard)
    }
}

fn main() {}
