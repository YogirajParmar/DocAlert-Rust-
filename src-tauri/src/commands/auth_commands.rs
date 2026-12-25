

use crate::db::connection::get_connection;
use crate::models::user::User;
use crate::repositories::user_repo;

#[tauri::command]
pub fn login(app: tauri::AppHandle, email: String, password: String) -> Result<String, String> {
    println!("login command received: {} / {}", email, password);

    let conn = get_connection(&app);

    let user = user_repo::find_user_by_email(&conn, &email).map_err(|_| "Database error")?;

    if let Some(user) = user {
        if user.email == password {
            // Later generate JWT
            let token = format!("token_for_user_{}", user.id.unwrap_or(0));
            Ok(token)
        } else {
            Err("Invalid password".into())
        }
    } else {
        Err("User not found".into())
    }
}


#[tauri::command]
pub fn signup(
    app: tauri::AppHandle,
    first_name: String,
    last_name: String,
    email: String,
    password: String,
) -> Result<String, String> {

    let conn = get_connection(&app);

    let user = User {
        id: None,
        first_name,
        last_name,
        email,
        password,
        created_at: None,
        updated_at: None,
    };

    let user_id = user_repo::create_user(&conn, &user).map_err(|e| {
        eprintln!("signup create_user failed: {e}");
        format!("Failed to create user: {e}")
    })?;

    Ok(format!("user_created_{}", user_id))
}
