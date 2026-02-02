pub mod error;
use crate::error::ConfigError;
use serde::de::DeserializeOwned;

pub trait FromConfig: Sized {
    type Config: DeserializeOwned;
    fn from_config(config: &Self::Config) -> Result<Self,ConfigError>;
}