use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Organization, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let auth_user = match user {
            Some(user) => {
                let organization_name = match user.org_id {
                    Some(org_id) => Organization::find(org_id).await?.map(|organization| organization.name),
                    None => None,
                };
                json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "organizationName": organization_name,
                    "role": user.role,
                })
            }
            None => json!(null),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({ "user": auth_user }),
            invitationAcceptUrl => request.session().ok().and_then(|session| session.get::<String>("invitationAcceptUrl")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
