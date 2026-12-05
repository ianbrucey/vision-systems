use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Organization, User};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let organization_name = match user.org_id {
        Some(org_id) => Organization::find(org_id).await?.map(|organization| organization.name),
        None => None,
    };

    Ok(inertia::render(
        "Dashboard",
        props! {
            "name" => &user.name,
            "email" => &user.email,
            "organizationName" => organization_name,
            "role" => &user.role,
        },
    ))
}
