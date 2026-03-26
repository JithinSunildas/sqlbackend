use serde::Deserialize;

#[derive(Deserialize)]
pub struct UserSubmission {
    pub mail: String,
    pub password: String,
}
