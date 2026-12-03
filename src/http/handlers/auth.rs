use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::Redirect;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let input: LoginInput = request.validate().await?;
    auth.attempt(&input.email, &input.password).await?;
    Ok(Redirect::to("/flows"))
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn register(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let input: RegisterInput = request.validate().await?;
    let user = create!(User {
        name: input.name,
        email: input.email,
        password: input.password,
    })
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::to("/flows"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}
