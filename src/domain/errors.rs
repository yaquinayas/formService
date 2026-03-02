use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {

    #[error("Form not found")]
    FormNotFound,

    #[error("Form version not found")]
    FormVersionNotFound,
    
    #[error("Persistence error")]
    PersistenceError,

    #[error("Validation error: {0}")]
    ValidationError(String),

}