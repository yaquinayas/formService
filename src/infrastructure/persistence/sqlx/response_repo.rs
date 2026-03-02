    use async_trait::async_trait;
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::domain::repositories::response_repository::ResponseRepository;
    use crate::domain::response::{FormResponse, ResponseData};
    use crate::domain::errors::DomainError;

    pub struct PgResponseRepository {
        pub pool: PgPool,
    }

    #[async_trait]
    impl ResponseRepository for PgResponseRepository {
        async fn save(
            &self,
            response: FormResponse,
            data: ResponseData,

        ) -> Result<(), DomainError>{

            let mut tx = self.pool.begin()
            .await
            .map_err(|_| DomainError::PersistenceError)?;

            sqlx::query!(
                "INSERT INTO forms_responses
                (id, form_id, form_version_id, user_id, submitted_at, metadata)
                VALUES ($1, $2, $3, $4, $5, $6)",
                response.id,
                response.form_id,
                response.form_version_id,
                response.user_id,
                response.submitted_at,
                response.metadata
            )
            .execute(&mut *tx)
            .await
            .map_err(|_| DomainError::PersistenceError)?;

            sqlx::query!(
                "INSERT INTO form_response_data
                (id, response_id, data)
                VALUES ($1, $2, $3)",
                data.id,
                data.response_id,
                data.data
            )
            .execute(&mut *tx)
            .await
            .map_err(|_| DomainError::PersistenceError)?;

            
            tx.commit()
                .await
                .map_err(|_| DomainError::PersistenceError)?;
            
            Ok(())
        }

        async fn find_by_form(
        &self,
        form_id: Uuid,
        limit: i64,
        offset: i64,
        ) -> Result<Vec<(FormResponse, ResponseData)>, DomainError> {
            let rows = sqlx::query!(
//Los campos submitted_at y metadata se marcan con "!" para indicar que no pueden ser nulos, lo que ayuda a SQLx a mapear correctamente los tipos de Rust.
                r#"
                SELECT
                fr.id,
                fr.form_id,
                fr.form_version_id,
                fr.user_id,
                fr.submitted_at as "submitted_at!",
                fr.metadata as "metadata!",
                frd.id as data_id,
                frd.response_id,
                frd.data
                FROM forms_responses fr
                JOIN form_response_data frd
                    ON fr.id = frd.response_id
                WHERE fr.form_id = $1
                ORDER BY fr.submitted_at DESC
                LIMIT $2 OFFSET $3
                "#,
                form_id,
                limit,
                offset
            )
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DomainError::PersistenceError)?;
            
            let mut results = Vec::with_capacity(rows.len());
            
            for row in rows {
               let response = FormResponse {
                        id: row.id,
                        form_id: row.form_id,
                        form_version_id: row.form_version_id,
                        user_id: row.user_id,
                        submitted_at: row.submitted_at,
                        metadata: row.metadata,
                    };
                let data = ResponseData {
                        id: row.data_id,
                        response_id: row.response_id,
                        data: row.data,
                    };
                results.push((response, data));
            
            }
            Ok(results)
        }

        async fn find_by_id(
            &self,
            response_id: Uuid,
        ) -> Result<Option<(FormResponse, ResponseData)>, DomainError> {
            // Aquí iría la lógica para consultar una respuesta específica por su ID usando SQLx.
            // Deberías realizar un JOIN entre las tablas de respuestas y datos de respuestas para obtener toda la información necesaria.
            // Recuerda manejar los errores adecuadamente y devolver la respuesta con sus datos asociados si se encuentra, o None si no existe.
            todo!("Implement find_by_id")
        } 
    }

