use crate::domain::entities::PersonalizacionConfig;
use crate::infrastructure::error::AppError;

#[cfg_attr(test, mockall::automock)]
pub trait PersonalizacionConfigRepository: Send + Sync {
    fn get_config(&self) -> Result<PersonalizacionConfig, AppError>;
    fn save_config(&self, config: &PersonalizacionConfig) -> Result<(), AppError>;
}
