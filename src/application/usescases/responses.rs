use uuid::Uuid;
use chrono::Utc;
use serde_json::{Value, json};

use crate::domain::response::{self, FormResponse, ResponseData};
use crate::domain::repositories::response_repository::ResponseRepository;
use crate:: domain::errors::DomainError;

pub struct SubmitResponseUseCase<R: ResponseRepository> {
    pub repo: R,
}

impl<R: ResponseRepository> SubmitResponseUseCase<R> {
    pub async fn execute(
        &self,
        form_id: Uuid,
        version_id: Uuid,
        user_id: Option<Uuid>,
        data: Value,
        metadata: Option<Value>,
        client_ip: Option<String>,
        user_agent: Option<String>,
    ) -> Result <Uuid, DomainError> {
        let response_id = Uuid::new_v4();
        
        let mut final_metadata = json!({
            "received_at": Utc::now(),
            "client_ip": client_ip,
            "user_agent": user_agent,
        });

        if let Some(extra) = metadata{
            if let (Some(base),Some(extra_obj)) =
                (final_metadata.as_object_mut(), extra.as_object()){
                    for (k,v) in extra_obj{
                        base.insert(k.clone(), v.clone());
                    }
                }
        }


        let response = FormResponse {
            id: response_id,
            form_id,
            form_version_id: version_id,
            user_id,
            submitted_at: Utc::now(),
            metadata: final_metadata,
        };

        let response_data = ResponseData {
            id: Uuid::new_v4(),
            response_id,
            data,
        };

        self.repo.save(response, response_data).await?;

        Ok(response_id)

    }

}