use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonalizacionConfig {
    pub nombre: String,
    pub logo_archivo: Option<String>,
    pub personalidad: String,
    pub updated_at: String,
    pub updated_by: Option<i64>,
}

impl Default for PersonalizacionConfig {
    fn default() -> Self {
        Self {
            nombre: "El Kioskon App".to_string(),
            logo_archivo: None,
            personalidad: String::new(),
            updated_at: String::new(),
            updated_by: None,
        }
    }
}
