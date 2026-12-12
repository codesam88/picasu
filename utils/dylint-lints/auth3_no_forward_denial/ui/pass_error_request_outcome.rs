// PASS: `Success`/`Error` of a `request::Outcome` enum inside a
// `FromRequest` impl must stay silent; only `Forward` warns. This pins the
// resolution arm's variant narrowing: the enum's def path ends in
// `request::Outcome`, so before the narrowing the arm fired on every variant.
//
// Layout mirrors Rocket: `Outcome` is defined inside the `request` module.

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
            return request::Outcome::Error((401, String::from("unauthorized")));
        }
        request::Outcome::Success(Guard)
    }
}

fn main() {}
