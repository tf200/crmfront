use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

use crate::{
    db::entities::UserStatus,
    features::auth::dto::UserResponse,
    http::pagination::{PageQuery, PaginatedResponse},
};

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateUserInput {
    #[validate(email)]
    pub email: String,

    #[validate(length(min = 8))]
    pub password: String,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub first_name: String,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub last_name: String,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub address: Option<String>,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub phone_number: Option<String>,

    #[validate(custom(function = "validate_role_code"))]
    pub role_code: String,
}

pub type CreateUserResponse = UserResponse;
pub type ListUsersResponse = PaginatedResponse<UserResponse>;
pub type UpdateUserResponse = UserResponse;

#[derive(Debug, Clone, Deserialize, Validate, Default)]
pub struct ListUsersQuery {
    #[serde(flatten)]
    #[validate(nested)]
    pub page: PageQuery,

    pub search: Option<String>,
}

impl ListUsersQuery {
    pub fn normalized_search(&self) -> Option<String> {
        self.search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    }
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[validate(schema(function = "validate_update_user_input"))]
pub struct UpdateUserInput {
    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub first_name: Option<String>,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub last_name: Option<String>,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub address: Option<String>,

    #[validate(custom(function = "validate_trimmed_non_empty"))]
    pub phone_number: Option<String>,

    #[validate(custom(function = "validate_role_code"))]
    pub role_code: Option<String>,

    pub status: Option<UserStatus>,
}

impl UpdateUserInput {
    pub fn normalized_first_name(&self) -> Option<String> {
        self.first_name.as_deref().map(str::trim).map(str::to_owned)
    }

    pub fn normalized_last_name(&self) -> Option<String> {
        self.last_name.as_deref().map(str::trim).map(str::to_owned)
    }

    pub fn normalized_address(&self) -> Option<String> {
        self.address.as_deref().map(str::trim).map(str::to_owned)
    }

    pub fn normalized_phone_number(&self) -> Option<String> {
        self.phone_number
            .as_deref()
            .map(str::trim)
            .map(str::to_owned)
    }

    pub fn normalized_role_code(&self) -> Option<String> {
        self.role_code
            .as_deref()
            .map(str::trim)
            .map(str::to_lowercase)
    }
}

fn validate_trimmed_non_empty(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::new("required"));
    }

    Ok(())
}

fn validate_role_code(value: &str) -> Result<(), ValidationError> {
    match value.trim() {
        "admin" | "employee" => Ok(()),
        _ => Err(ValidationError::new("invalid_role")),
    }
}

fn validate_update_user_input(input: &UpdateUserInput) -> Result<(), ValidationError> {
    if input.first_name.is_none()
        && input.last_name.is_none()
        && input.address.is_none()
        && input.phone_number.is_none()
        && input.role_code.is_none()
        && input.status.is_none()
    {
        return Err(ValidationError::new("at_least_one_field_required"));
    }

    Ok(())
}
