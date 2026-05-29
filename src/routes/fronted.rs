use askama::Template;
use tokio::try_join;
use crate::models::{Asset, OwnedAsset};
use crate::filters; 

use axum::{Form, Router, response::{Html, Redirect, IntoResponse}, routing::get};

use axum_extra::extract::{cookie::Cookie, CookieJar};
use serde::Deserialize;

use crate::{
    app::AppState, 
    auth::user::{UnauthenticatedUser, User}, 
    error::AppError, 
    repository::Repository
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/register", get(register_page).post(register))
        .route("/logout", get(logout))
        .route("/assets", get(assets).post(purchase_asset))
        .route("/create_asset", axum::routing::post(create_asset))
        .route("/edit_asset", axum::routing::post(edit_asset))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Template)]
#[template(path = "register.html")]
struct RegisterPage;

async fn register_page() -> Result<Html<String>, AppError> {
    let html = RegisterPage.render()?;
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
    Form(request): Form<LoginForm>
) -> Result<impl IntoResponse, AppError> {
    
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = unauth_user.authenticate(&repository).await?;
    let token = user.auth_token()?;
    let cookie = Cookie::build(("token", token)).http_only(true);

    Ok((jar.add(cookie), Redirect::to("/")))
}

async fn register(
    repository: Repository,
    jar: CookieJar,
    Form(request): Form<LoginForm>
) -> Result<impl IntoResponse, AppError> {
    
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = unauth_user.register(&repository).await?;
    let token = user.auth_token()?;
    let cookie = Cookie::build(("token", token)).http_only(true);

    Ok((jar.add(cookie), Redirect::to("/")))
}

pub async fn logout(jar: CookieJar) -> impl IntoResponse {
   (jar.remove("token"), Redirect::to("/login"))
}

async fn index(maybe_user: Option<User>) -> Result<Redirect, AppError> {
    match maybe_user{
        Some(_) => Ok(Redirect::to("/assets")),
        None => Ok(Redirect::to("/login")),
    }
}

#[derive(Template)]
#[template(path = "assets.html")]
pub struct AssetsPage {
    pub owned_assets: Vec<OwnedAsset>,
    pub available_assets: Vec<Asset>,
    pub user: User,
}
pub async fn assets(repository: Repository, user: User) -> Result<Html<String>, AppError> {
    let (owned_assets, available_assets) = try_join!(
        repository.list_owned_assets(user.id()),
        repository.list_assets()
    )?;

    let html = AssetsPage {
        owned_assets,
        available_assets,
        user,
    }
    .render()?;
    
    Ok(Html(html))
}

#[derive(Deserialize)]
pub struct PurchaseAssetForm {
    asset_id: i64,
    unit_value: f64,
    quantity: f64,
}

pub async fn purchase_asset(
    repository: Repository,
    user: User,
    Form(request): Form<PurchaseAssetForm>,
) -> Result<Redirect, AppError> {
    repository
        .insert_owned_asset(
            user.id(),
            request.asset_id,
            request.quantity,
            request.unit_value,
        )
        .await?;

    Ok(Redirect::to("/assets"))
}

#[derive(Deserialize)]
pub struct CreateAssetForm {
    name: String,
    unit_value: f64,
}

pub async fn create_asset(
    repository: Repository,
    _user: User,
    Form(request): Form<CreateAssetForm>,
) -> Result<Redirect, AppError> {
    repository.create_asset(request.name, request.unit_value).await?;
    Ok(Redirect::to("/assets"))
}

#[derive(Deserialize)]
pub struct EditAssetForm {
    id: i64,
    name: String,
    unit_value: f64,
}

pub async fn edit_asset(
    repository: Repository,
    _user: User,
    Form(request): Form<EditAssetForm>,
) -> Result<Redirect, AppError> {
    repository.update_asset(request.id, Some(request.name), Some(request.unit_value)).await?;
    Ok(Redirect::to("/assets"))
}
