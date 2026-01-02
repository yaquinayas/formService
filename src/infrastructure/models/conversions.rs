use crate::domain::form::{Form, FormVersion};

impl From<FormEntity> for Form {
    fn from(entity: FormEntity) -> Self {
        fn from(entity: FormEntity) -> Self {
            Self {
                id: entity.id,
                name: entity.name,
                description: entity.description,
            }
        }
    }
}

impl From<FormVersionEntity> for FormVersion {
    fn from(entity: FormVersionEntity) -> Self {
        Self {
            id: entity.id,
            form_id: entity.form_id,
            version: entity.version,
            structure: entity.structure,
        }
    }
}