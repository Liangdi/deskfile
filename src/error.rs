use thiserror::Error;

#[derive(Error, Debug)]
pub enum DeskfileError {
    #[error("Invalid desktop file format: {0}")]
    InvalidFormat(String),
    
    #[error("Missing required field: {0}")]
    MissingField(String),
    
    #[error("Invalid field value: {0}")]
    InvalidFieldValue(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("File validation failed: {0}")]
    ValidationFailed(String),
    
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    
    #[error("Custom field error: {0}")]
    CustomFieldError(String),
}

pub type Result<T> = std::result::Result<T, DeskfileError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = DeskfileError::MissingField("Name".to_string());
        assert_eq!(error.to_string(), "Missing required field: Name");
        
        let error = DeskfileError::InvalidFormat("Test format".to_string());
        assert_eq!(error.to_string(), "Invalid desktop file format: Test format");
    }
}