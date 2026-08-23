use askama::Template;
use axum::{
    Form, Router,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use axum_extra::{extract::CookieJar, extract::cookie::Cookie};
use serde::Deserialize;

use crate::{
    app::AppState,
    auth::user::{UnauthenticatedUser, User},
    error::AppError,
    models::Asset,
    repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/assets/create", post(create_asset))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

async fn login(
    repository: Repository,
    jar: CookieJar,
    Form(request): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);

    let user = match unauth_user.authenticate(&repository).await {
        Ok(user) => user,
        Err(AppError::UserDoesNotExist) => unauth_user.register(&repository).await?,
        Err(other_err) => return Err(other_err),
    };

    let token = user.auth_token()?;

    let cookie = Cookie::build(("token", token))
        .http_only(true)
        .path("/");

    Ok((jar.add(cookie), Redirect::to("/")))
}

#[derive(Deserialize)]
struct CreateAssetForm {
    name: String,
    unit_value: f64,
}

async fn create_asset(
    user: User,
    repository: Repository,
    Form(request): Form<CreateAssetForm>,
) -> Result<impl IntoResponse, AppError> {
    repository
        .create_asset(user.id(), request.name, request.unit_value)
        .await?;

    Ok(Redirect::to("/"))
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    username: String,
    assets: Vec<Asset>,
    total_value: f64,
}

async fn index(
    maybe_user: Option<User>,
    repository: Repository,
) -> Result<Response, AppError> {
    match maybe_user {
        Some(user) => {
            let assets = repository.list_assets(user.id()).await?;

            let total_value = assets
                .iter()
                .map(|asset| asset.unit_value)
                .sum::<f64>();

            let template = DashboardTemplate {
                username: user.username().clone(),
                assets,
                total_value,
            };

            Ok(Html(template.render()?).into_response())
        }

        None => Ok(Redirect::to("/login").into_response()),
    }
}
