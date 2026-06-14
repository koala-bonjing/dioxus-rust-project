use axum::{Json, extract::Path, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest{
    pub name: String,
    pub email: String
}

#[derive(Debug, Serialize)]
pub struct CreateUserResponse{
    pub id: u32,
    pub name: String,
    pub email: String
}

pub async fn create_user(Json(pay_load): Json<CreateUserRequest>) 
-> Result<Json<CreateUserResponse>, StatusCode>{

    if pay_load.name.is_empty() || pay_load.email.is_empty(){
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(Json(CreateUserResponse {id: 1, name: pay_load.name, email: pay_load.email}))
}

pub async fn get_user(Path(id): Path<u32>) -> Result<Json<CreateUserResponse>, StatusCode>{
   if id == 0 {
    return  Err(StatusCode::BAD_REQUEST);
   }

   Ok(Json(CreateUserResponse {
    id,
    name: "Sonny".to_string(),
    email: "sonny@email.com".to_string()
}))
}
