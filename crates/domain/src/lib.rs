//! Transport-independent Milestone 1 domain types. No AI assertion is verified here.
mod requirement_quantities;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationState {
    Verified,
    Unverified,
    Conflicting,
    NotAvailable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateProject {
    pub name: String,
    pub description: String,
    pub natural_language_requirements: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    #[serde(default)]
    pub identity_revision: i64,
    #[serde(default)]
    pub updated_at: Option<String>,
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub natural_language_requirements: String,
    pub verification_state: VerificationState,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct DomainError(pub &'static str);

impl Project {
    pub fn new(input: CreateProject) -> Result<Self, DomainError> {
        let name = input.name.trim();
        if name.is_empty() || name.chars().count() > 120 {
            return Err(DomainError("Project name must contain 1–120 characters"));
        }
        if input.description.chars().count() > 4_000 {
            return Err(DomainError("Description must not exceed 4,000 characters"));
        }
        let requirements = input.natural_language_requirements.trim();
        if requirements.is_empty() || requirements.chars().count() > 30_000 {
            return Err(DomainError("Requirements must contain 1–30,000 characters"));
        }
        Ok(Self {
            identity_revision: 0,
            updated_at: None,
            id: Uuid::new_v4(),
            name: name.to_owned(),
            description: input.description.trim().to_owned(),
            natural_language_requirements: requirements.to_owned(),
            verification_state: VerificationState::Unverified,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> CreateProject {
        CreateProject {
            name: " Tracker ".into(),
            description: "Prototype".into(),
            natural_language_requirements: " Battery powered location tracker ".into(),
        }
    }

    #[test]
    fn user_input_is_never_automatically_verified() {
        let project = Project::new(input()).unwrap();
        assert_eq!(project.name, "Tracker");
        assert_eq!(project.verification_state, VerificationState::Unverified);
        assert_ne!(project.id, Project::new(input()).unwrap().id);
    }

    #[test]
    fn rejects_empty_or_oversized_input() {
        let mut value = input();
        value.name = "  ".into();
        assert!(Project::new(value).is_err());
        let mut value = input();
        value.natural_language_requirements = "x".repeat(30_001);
        assert!(Project::new(value).is_err());
    }

    #[test]
    fn client_cannot_set_verification_state() {
        let mut value = serde_json::to_value(input()).unwrap();
        value["verification_state"] = "VERIFIED".into();
        assert!(serde_json::from_value::<CreateProject>(value).is_err());
    }
}

pub mod requirements;

pub mod research;

pub mod comparison;

pub mod functional;

pub mod power;

pub mod components;
pub mod selection;
pub mod verification;

pub mod completeness;

pub mod traceability;

pub mod diagram;
