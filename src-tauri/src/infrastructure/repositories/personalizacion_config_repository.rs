use rusqlite::params;

use crate::domain::entities::PersonalizacionConfig;
use crate::domain::repositories::PersonalizacionConfigRepository;
use crate::infrastructure::database::DB;
use crate::infrastructure::error::AppError;

#[cfg(test)]
use crate::infrastructure::database::fresh_test_db;

pub struct SqlitePersonalizacionConfigRepository;

impl Default for SqlitePersonalizacionConfigRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl SqlitePersonalizacionConfigRepository {
    pub fn new() -> Self {
        Self
    }
}

impl PersonalizacionConfigRepository for SqlitePersonalizacionConfigRepository {
    fn get_config(&self) -> Result<PersonalizacionConfig, AppError> {
        let conn = DB.lock().map_err(|e| AppError::Internal(e.to_string()))?;

        match conn.query_row(
            "SELECT nombre, logo_archivo, personalidad, updated_at, updated_by
             FROM personalizacion_config WHERE id = 1",
            [],
            |row| {
                Ok(PersonalizacionConfig {
                    nombre: row.get(0)?,
                    logo_archivo: row.get(1)?,
                    personalidad: row.get(2)?,
                    updated_at: row.get(3)?,
                    updated_by: row.get(4)?,
                })
            },
        ) {
            Ok(config) => Ok(config),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(PersonalizacionConfig::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn save_config(&self, config: &PersonalizacionConfig) -> Result<(), AppError> {
        let conn = DB.lock().map_err(|e| AppError::Internal(e.to_string()))?;

        conn.execute(
            "INSERT INTO personalizacion_config
             (id, nombre, logo_archivo, personalidad, updated_at, updated_by)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                 nombre = excluded.nombre,
                 logo_archivo = excluded.logo_archivo,
                 personalidad = excluded.personalidad,
                 updated_at = excluded.updated_at,
                 updated_by = excluded.updated_by",
            params![
                config.nombre,
                config.logo_archivo,
                config.personalidad,
                config.updated_at,
                config.updated_by
            ],
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_config_returns_seeded_defaults() {
        let _guard = fresh_test_db();
        let repo = SqlitePersonalizacionConfigRepository::new();

        let config = repo.get_config().unwrap();
        assert_eq!(config.nombre, "El Kioskon App");
        assert_eq!(config.logo_archivo, None);
        assert_eq!(config.personalidad, "");
    }

    #[test]
    fn save_config_persists_and_keeps_single_row() {
        let _guard = fresh_test_db();
        let repo = SqlitePersonalizacionConfigRepository::new();
        let config = PersonalizacionConfig {
            nombre: "Mi Kiosco".to_string(),
            logo_archivo: Some("logo-1.png".to_string()),
            personalidad: "Café de especialidad".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            updated_by: Some(1),
        };

        repo.save_config(&config).unwrap();

        let loaded = repo.get_config().unwrap();
        assert_eq!(loaded, config);
        let count: i64 = DB
            .lock()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM personalizacion_config", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 1);
    }
}
