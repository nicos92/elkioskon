use std::sync::Mutex;

use tauri::State;

use crate::api::commands::permissions::check_permission;
use crate::application::services::{log_audit, opt_str, AuditDetail, PersonalizacionConfigService};
use crate::domain::entities::{AuditAction, AuditScreen, PermissionCode, PersonalizacionConfig};
use crate::infrastructure::error::AppError;
use crate::infrastructure::logo_storage::{
    eliminar_copia_logo, guardar_copia_logo, logo_data_url, validar_logo,
};

pub struct PersonalizacionAppState {
    pub personalizacion_config_service: Mutex<PersonalizacionConfigService>,
}

impl Default for PersonalizacionAppState {
    fn default() -> Self {
        Self::new()
    }
}

impl PersonalizacionAppState {
    pub fn new() -> Self {
        Self {
            personalizacion_config_service: Mutex::new(PersonalizacionConfigService::new()),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct SavePersonalizacionConfigRequest {
    pub nombre: String,
    pub personalidad: String,
    pub logo_path: Option<String>,
}

#[tauri::command(async)]
pub fn get_personalizacion_config(
    user_id: i64,
    state: State<PersonalizacionAppState>,
) -> Result<PersonalizacionConfig, AppError> {
    let _ = user_id;
    let service = state
        .personalizacion_config_service
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    service.get()
}

#[tauri::command(async)]
pub fn get_logo_personalizado(
    user_id: i64,
    state: State<PersonalizacionAppState>,
) -> Result<String, AppError> {
    let _ = user_id;
    let service = state
        .personalizacion_config_service
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let config = service.get()?;

    Ok(logo_data_url(config.logo_archivo.as_deref()))
}

#[tauri::command(async)]
pub fn update_personalizacion_config(
    user_id: i64,
    request: SavePersonalizacionConfigRequest,
    state: State<PersonalizacionAppState>,
) -> Result<PersonalizacionConfig, AppError> {
    check_permission(user_id, PermissionCode::ConfigurarPersonalizacion)?;

    let service = state
        .personalizacion_config_service
        .lock()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let antes = service.get()?;
    let logo_anterior = antes.logo_archivo.clone();

    let logo_archivo = if let Some(ruta) = request.logo_path {
        let (bytes, extension) = validar_logo(std::path::Path::new(&ruta))?;
        Some(guardar_copia_logo(&bytes, &extension)?)
    } else {
        logo_anterior.clone()
    };

    let config = PersonalizacionConfig {
        nombre: request.nombre,
        personalidad: request.personalidad,
        logo_archivo: logo_archivo.clone(),
        updated_at: antes.updated_at.clone(),
        updated_by: antes.updated_by,
    };

    if let Err(error) = service.save(&config, user_id) {
        if logo_archivo != logo_anterior {
            eliminar_copia_logo(logo_archivo.as_deref());
        }
        return Err(error);
    }

    if logo_archivo != logo_anterior {
        eliminar_copia_logo(logo_anterior.as_deref());
    }

    let guardado = service.get()?;

    let detail = AuditDetail::new("personalizacion", "Identidad visual")
        .cambio("nombre", &antes.nombre, &guardado.nombre)
        .cambio("personalidad", &antes.personalidad, &guardado.personalidad)
        .cambio(
            "logo_archivo",
            opt_str(&antes.logo_archivo),
            opt_str(&guardado.logo_archivo),
        )
        .to_json();
    log_audit(
        user_id,
        AuditScreen::Configuracion,
        AuditAction::Update,
        Some(detail),
    )?;

    Ok(guardado)
}
