use std::sync::Mutex;

#[derive(Default)]
pub struct Session {
    user_id: Mutex<Option<i32>>,
}

impl Session {
    pub fn current_user_id(&self) -> Result<Option<i32>, String> {
        self.user_id
            .lock()
            .map(|id| *id)
            .map_err(|_| "Session unavailable".to_owned())
    }

    pub fn require_user_id(&self) -> Result<i32, String> {
        self.current_user_id()?
            .ok_or_else(|| "Please sign in first".to_owned())
    }

    pub fn sign_in(&self, id: i32) -> Result<(), String> {
        *self.user_id.lock().map_err(|_| "Session unavailable")? = Some(id);
        Ok(())
    }

    pub fn sign_out(&self) -> Result<(), String> {
        *self.user_id.lock().map_err(|_| "Session unavailable")? = None;
        Ok(())
    }
}
