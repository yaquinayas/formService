use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;


use crate::application::usescases::forms::FormRepository;
use crate::domain::form::{Form, FormVersion};
use crate::application::errors::AppError;

pub struct SqlxFormRepository {
    pool: PgPool,
}

impl SqlxFormRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl FormRepository for SqlxFormRepository {
    async fn create_form_with_initial_version(
        &self,
        form: Form,
        structure: Value,
    ) -> Result<Form, AppError> {
        // Aquí iría la lógica para insertar el formulario y su versión inicial en la base de datos usando SQLx.
        // Por ejemplo, podrías usar una transacción para asegurarte de que ambos inserts se realicen correctamente.
        // Recuerda manejar los errores adecuadamente y devolver el formulario creado con su ID generado
        
        let mut tx = self.pool.begin().await?;
            
        
        sqlx::query!(
            "INSERT INTO forms (id, name, description, created_by) VALUES ($1, $2, $3, $4)",
            form.id,
            form.name,
            form.description,
            form.created_by
        )
        .execute(&mut *tx)
        .await?;
        
        sqlx::query!(
            "INSERT INTO form_versions (id, form_id, version, structure) VALUES ($1, $2, $3, $4)",
            Uuid::new_v4(),
            form.id,
            1, // versión inicial
            structure
        )
        .execute(&mut *tx)
        .await?;
        
        tx.commit().await?;
        
        Ok(form)
    }
    async fn create_new_version(
        &self,
        form_id: Uuid,
        structure: Value,
    ) -> Result<FormVersion, AppError> {
        //transacción

        let mut tx = self.pool.begin().await?;

        let last_version = sqlx::query!(
            r#"SELECT version FROM form_versions WHERE form_id = $1 ORDER BY version DESC LIMIT 1"#,
            form_id
        )
        .fetch_optional(&mut *tx)
        .await?;

        let next_version = match last_version {
            Some(record) => record.version + 1,
            None => 1, // Si no hay versiones, esta será la primera
        };
        
        let new_version = FormVersion {
            id: Uuid::new_v4(),
            form_id,
            version: next_version,
            structure,
        };
        
        sqlx::query!(
            "INSERT INTO form_versions (id, form_id, version, structure) VALUES ($1, $2, $3, $4)",
            new_version.id,
            new_version.form_id,
            new_version.version,
            new_version.structure
        )
        .execute(&self.pool)
        .await?;
        
        Ok(new_version)
    }

    async fn get_version_form(&self, form_id: Uuid, version: i32) -> Result<FormVersion, AppError> {

        // Aquí iría la lógica para obtener una versión específica del formulario desde la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver la versión encontrada.
        
        let record = sqlx::query!(
            "SELECT id, form_id, version, structure FROM form_versions WHERE form_id = $1 AND version = $2",
            form_id,
            version
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(FormVersion {
            id: record.id,
            form_id: record.form_id,
            version: record.version,
            structure: record.structure,
        })
    }
    async fn get_last_version_form(&self, form_id: Uuid) -> Result<FormVersion, AppError> {
        // Aquí iría la lógica para obtener la última versión del formulario desde la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver la versión encontrada.
        
        let record = sqlx::query!(
            "SELECT id, form_id, version, structure FROM form_versions WHERE form_id = $1 ORDER BY version DESC LIMIT 1",
            form_id
        )
        .fetch_one(&self.pool)
        .await?;
        
        Ok(FormVersion {
            id: record.id,
            form_id: record.form_id,
            version: record.version,
            structure: record.structure,
        })
    }
    async fn get_versions_form(&self, form_id: Uuid) -> Result<Vec<FormVersion>, AppError> {
        // Aquí iría la lógica para obtener todas las versiones de un formulario desde la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver las versiones encontradas.
        let records = sqlx::query!(
            "SELECT id, form_id, version, structure FROM form_versions WHERE form_id = $1 ORDER BY version ASC",
            form_id
        )
        .fetch_all(&self.pool)
        .await?;
    
        let mut versions = Vec::new();
        for record in records {
            versions.push(FormVersion {
                id: record.id,
                form_id: record.form_id,
                version: record.version,
                structure: record.structure,
            });
        }
        Ok(versions)
    
    }
    async fn get_forms_by_user(&self, user_id: Uuid) -> Result<Vec<Form>, AppError> {
        // Aquí iría la lógica para obtener todos los formularios creados por un usuario específico desde la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver los formularios encontrados.
        
        let records = sqlx::query!(
            "SELECT id, name, description, created_by FROM forms WHERE created_by = $1",
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
    
        let mut forms = Vec::new();
        for record in records {
            forms.push(Form {
                id: record.id,
                name: record.name,
                description: record.description,
                created_by: record.created_by,
            });
        }
        Ok(forms)
    }
    async fn get_form_by_id(&self, form_id: Uuid) -> Result<Form, AppError> {
        // Aquí iría la lógica para obtener un formulario por su ID desde la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver el formulario encontrado.  
        let record = sqlx::query!(
            "SELECT id, name, description, created_by FROM forms WHERE id = $1",
            form_id
        )
        .fetch_one(&self.pool)
        .await?;
        //imprimir en consola record
        tracing::info!("Record retrieved: {:?}", record);
        Ok(Form {
            id: record.id,
            name: record.name,
            description: record.description,
            created_by: record.created_by,
        })
    }
    async fn update_form_version(
        &self,
        form_id: Uuid,
        version: i32,
        structure: Value,
        name: String,
        description: Option<String>,
    ) -> Result<FormVersion, AppError> {
        // Aquí iría la lógica para actualizar la estructura de una versión específica del formulario en la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente y devolver la versión actualizada.
        
        let mut tx = self.pool.begin().await?;

        sqlx::query!(
            "UPDATE form_versions SET structure = $1 WHERE form_id = $2 AND version = $3",
            structure,
            form_id,
            version
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            "UPDATE forms SET name = $1, description = $2 WHERE id = $3",
            name,
            description,
            form_id
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        //devolver success

    
        Ok(FormVersion {
            id: Uuid::new_v4(), // Este ID no es relevante para la actualización
            form_id,
            version,
            structure,
        })
    }
    async fn delete_form(&self, form_id: Uuid) -> Result<(), AppError> {
        // Aquí iría la lógica para eliminar un formulario y todas sus versiones de la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente.
        
        let mut tx = self.pool.begin().await?;
        
        sqlx::query!(
            "DELETE FROM form_versions WHERE form_id = $1",
            form_id
        )
        .execute(&mut *tx)
        .await?;
        
        sqlx::query!(
            "DELETE FROM forms WHERE id = $1",
            form_id
        )
        .execute(&mut *tx)
        .await?;
        
        tx.commit().await?;
        
        Ok(())
    }

    async fn delete_version(&self, version_id: Uuid) -> Result<(), AppError> {
        
        sqlx::query!(
            "DELETE FROM form_versions WHERE id = $1",
            version_id
        )
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    async fn archive_form(&self, form_id: Uuid, state: bool) -> Result<(), AppError> {
        // Aquí iría la lógica para marcar un formulario como archivado en la base de datos usando SQLx.
        // Asegúrate de manejar los errores adecuadamente.
        
        sqlx::query!(
            "UPDATE forms SET archived = $2 WHERE id = $1",
            form_id,
            state
        )
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}