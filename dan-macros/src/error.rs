use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("invalid field: {key}")]
    InvalidField {
        key: String,
        #[source]
        err: Box<dyn std::error::Error + Send + Sync>,
    },
}
