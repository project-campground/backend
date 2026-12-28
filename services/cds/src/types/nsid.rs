use atproto_record::nsid::check_nsid;
use rocket::data::{Data, FromData, Outcome, ToByteUnit};
use rocket::form::error::ErrorKind;
use rocket::form::{Errors, FromFormField, ValueField};
use rocket::http::Status;
use rocket::request::Request;
use serde::Deserialize;

#[derive(Debug, PartialEq, Eq, Clone, Deserialize)]
pub struct Nsid(String);

#[async_trait]
impl<'a> FromFormField<'a> for Nsid {
    fn from_value(field: ValueField<'a>) -> rocket::form::Result<'a, Self> {
        let value = field.value;

        match check_nsid(&value).err() {
            // Return the only error that is given with as much info as possible
            Some(err) => Err(Errors::from(ErrorKind::Validation(err.into()))
                .with_name(field.name)
                .with_value(value)),
            // Everything is alright
            None => Ok(Nsid(value.to_string())),
        }
    }
}

impl ToString for Nsid {
    fn to_string(&self) -> String {
        self.0.clone()
    }
}

#[derive(Debug)]
pub enum NsidError {
    TooLarge,
    SyntaxError(&'static str),
    Error(std::io::Error),
}

impl<'a> From<&'a Nsid> for &'a str {
    fn from(value: &'a Nsid) -> Self {
        value.0.as_str()
    }
}
impl<'a> From<Nsid> for String {
    fn from(value: Nsid) -> Self {
        value.0.clone()
    }
}

#[rocket::async_trait]
impl<'a> FromData<'a> for Nsid {
    type Error = NsidError;
    async fn from_data(_: &'a Request<'_>, data: Data<'a>) -> Outcome<'a, Self> {
        let value = match data.open(318.bytes()).into_string().await {
            Ok(value) if value.is_complete() => value.into_inner(),
            Ok(_) => return Outcome::Error((Status::BadRequest, NsidError::TooLarge)),
            Err(err) => return Outcome::Error((Status::BadRequest, NsidError::Error(err))),
        };

        match check_nsid(&value).err() {
            Some(err) => Outcome::Error((Status::BadRequest, NsidError::SyntaxError(err))),
            None => Outcome::Success(Nsid(value)),
        }
    }
}
