use std::sync::Arc;

use chrono::Utc;

use crate::domain::entities::PersonalizacionConfig;
use crate::domain::repositories::PersonalizacionConfigRepository;
use crate::infrastructure::error::AppError;
use crate::infrastructure::repositories::SqlitePersonalizacionConfigRepository;

const MAX_NOMBRE: usize = 120;
const MAX_PERSONALIDAD: usize = 2000;

pub struct PersonalizacionConfigService {
    repository: Arc<dyn PersonalizacionConfigRepository>,
}

impl Default for PersonalizacionConfigService {
    fn default() -> Self {
        Self::new()
    }
}

impl PersonalizacionConfigService {
    pub fn new() -> Self {
        Self::with_repository(Arc::new(SqlitePersonalizacionConfigRepository::new()))
    }

    pub fn with_repository(repository: Arc<dyn PersonalizacionConfigRepository>) -> Self {
        Self { repository }
    }

    pub fn get(&self) -> Result<PersonalizacionConfig, AppError> {
        self.repository.get_config()
    }

    pub fn validate(config: &PersonalizacionConfig) -> Result<(), AppError> {
        let nombre = config.nombre.trim();
        if nombre.is_empty() {
            return Err(AppError::PersonalizacionInvalida(
                "el nombre no puede estar vacío".to_string(),
            ));
        }
        if nombre.chars().count() > MAX_NOMBRE {
            return Err(AppError::PersonalizacionInvalida(format!(
                "el nombre no puede superar los {} caracteres",
                MAX_NOMBRE
            )));
        }
        if config.personalidad.chars().count() > MAX_PERSONALIDAD {
            return Err(AppError::PersonalizacionInvalida(format!(
                "la personalidad no puede superar los {} caracteres",
                MAX_PERSONALIDAD
            )));
        }
        if let Some(logo) = &config.logo_archivo {
            if logo.contains('/') || logo.contains('\\') || logo.contains("..") {
                return Err(AppError::PersonalizacionInvalida(
                    "el nombre del logo no es válido".to_string(),
                ));
            }
        }

        Ok(())
    }

    pub fn save(&self, config: &PersonalizacionConfig, user_id: i64) -> Result<(), AppError> {
        Self::validate(config)?;

        let mut config = config.clone();
        config.nombre = config.nombre.trim().to_string();
        config.updated_at = Utc::now().to_rfc3339();
        config.updated_by = Some(user_id);
        self.repository.save_config(&config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::repositories::personalizacion_config_repository::MockPersonalizacionConfigRepository;

    fn config_valida() -> PersonalizacionConfig {
        PersonalizacionConfig {
            nombre: "Mi Kiosco".to_string(),
            logo_archivo: None,
            personalidad: "Atención rápida y amable".to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn validate_rechaza_nombre_vacio() {
        let config = PersonalizacionConfig {
            nombre: "   ".to_string(),
            ..config_valida()
        };
        assert!(matches!(
            PersonalizacionConfigService::validate(&config),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn validate_rechaza_nombre_demasiado_largo() {
        let config = PersonalizacionConfig {
            nombre: "a".repeat(MAX_NOMBRE + 1),
            ..config_valida()
        };
        assert!(matches!(
            PersonalizacionConfigService::validate(&config),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn validate_rechaza_logo_con_path_traversal() {
        let config = PersonalizacionConfig {
            logo_archivo: Some("../logo.png".to_string()),
            ..config_valida()
        };
        assert!(matches!(
            PersonalizacionConfigService::validate(&config),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn save_normaliza_y_audita_el_usuario() {
        let mut repository = MockPersonalizacionConfigRepository::new();
        repository
            .expect_save_config()
            .times(1)
            .withf(|config| {
                config.nombre == "Mi Kiosco"
                    && config.updated_by == Some(7)
                    && !config.updated_at.is_empty()
            })
            .returning(|_| Ok(()));
        let service = PersonalizacionConfigService::with_repository(Arc::new(repository));

        let config = PersonalizacionConfig {
            nombre: "  Mi Kiosco  ".to_string(),
            ..config_valida()
        };
        service.save(&config, 7).unwrap();
    }
}
