use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::sync::{Mutex, MutexGuard, PoisonError};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

use crate::infrastructure::database::get_logos_dir;
use crate::infrastructure::error::AppError;

const MAX_LOGO_BYTES: u64 = 5 * 1024 * 1024;
const LOGO_DEFAULT: &[u8] = include_bytes!("../../../public/icon.svg");

#[cfg(test)]
static TEST_LOGO_LOCK: Mutex<()> = Mutex::new(());

/// Validates an image chosen by the user and returns its bytes plus the
/// normalized extension inferred from the magic number, not from the name.
pub fn validar_logo(path: &Path) -> Result<(Vec<u8>, String), AppError> {
    let metadata = fs::metadata(path).map_err(|e| {
        AppError::PersonalizacionInvalida(format!("no se pudo leer el archivo ({})", e))
    })?;
    if !metadata.is_file() {
        return Err(AppError::PersonalizacionInvalida(
            "la ruta elegida no es un archivo".to_string(),
        ));
    }
    if metadata.len() > MAX_LOGO_BYTES {
        return Err(AppError::PersonalizacionInvalida(
            "el logo no puede superar los 5 MB".to_string(),
        ));
    }

    let bytes = fs::read(path).map_err(|e| {
        AppError::PersonalizacionInvalida(format!("no se pudo leer el archivo ({})", e))
    })?;
    let detectada = detectar_extension(&bytes).ok_or_else(|| {
        AppError::PersonalizacionInvalida("el logo debe ser PNG, JPEG, GIF o WEBP".to_string())
    })?;

    let declarada = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let declarada_normalizada = if declarada == "jpeg" {
        "jpg"
    } else {
        declarada.as_str()
    };
    if declarada_normalizada != detectada {
        return Err(AppError::PersonalizacionInvalida(format!(
            "la extensión .{} no coincide con el contenido del archivo",
            declarada
        )));
    }

    Ok((bytes, detectada.to_string()))
}

/// Copies the validated bytes into the app data directory and returns only
/// the file name, which is what gets persisted in SQLite.
pub fn guardar_copia_logo(bytes: &[u8], extension: &str) -> Result<String, AppError> {
    if !["png", "jpg", "gif", "webp"].contains(&extension) {
        return Err(AppError::PersonalizacionInvalida(
            "extensión de logo no soportada".to_string(),
        ));
    }

    let destino = get_logos_dir();
    fs::create_dir_all(&destino).map_err(|e| {
        AppError::PersonalizacionInvalida(format!("no se pudo crear la carpeta de logos ({})", e))
    })?;

    let nombre = format!("logo-{}.{}", ahora_en_milis(), extension);
    fs::write(destino.join(&nombre), bytes).map_err(|e| {
        AppError::PersonalizacionInvalida(format!("no se pudo guardar el logo ({})", e))
    })?;

    Ok(nombre)
}

/// Removes the previous copy once the new one is safely written. A bad name
/// is ignored instead of being joined into a path outside the logos folder.
pub fn eliminar_copia_logo(nombre: Option<&str>) {
    if let Some(nombre) = nombre.filter(|nombre| nombre_seguro(nombre)) {
        let _ = fs::remove_file(get_logos_dir().join(nombre));
    }
}

/// Builds a data URL from the stored logo. Any problem falls back to the
/// embedded SVG so the UI never has to handle a missing asset.
pub fn logo_data_url(nombre: Option<&str>) -> String {
    let (bytes, mime) = nombre
        .filter(|nombre| nombre_seguro(nombre))
        .and_then(|nombre| fs::read(get_logos_dir().join(nombre)).ok())
        .filter(|bytes| !bytes.is_empty() && bytes.len() as u64 <= MAX_LOGO_BYTES)
        .and_then(|bytes| {
            detectar_extension(&bytes).map(|extension| (bytes, mime_from_extension(extension)))
        })
        .unwrap_or_else(|| (LOGO_DEFAULT.to_vec(), "image/svg+xml"));

    format!("data:{};base64,{}", mime, STANDARD.encode(bytes))
}

fn nombre_seguro(nombre: &str) -> bool {
    !nombre.is_empty()
        && !nombre.contains('/')
        && !nombre.contains('\\')
        && !nombre.contains("..")
        && Path::new(nombre).file_name().is_some()
}

fn detectar_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn mime_from_extension(extension: &str) -> &'static str {
    match extension {
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

fn ahora_en_milis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_millis())
        .unwrap_or_default()
}

#[cfg(test)]
fn logo_test_guard() -> MutexGuard<'static, ()> {
    let guard = TEST_LOGO_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let _ = fs::remove_dir_all(get_logos_dir());
    fs::create_dir_all(get_logos_dir()).unwrap();
    guard
}

#[cfg(test)]
fn archivo_temporal(nombre: &str, bytes: &[u8]) -> PathBuf {
    let ruta = std::env::temp_dir().join(nombre);
    fs::write(&ruta, bytes).unwrap();
    ruta
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 1];

    #[test]
    fn valida_y_copia_un_logo_png() {
        let _guard = logo_test_guard();
        let origen = archivo_temporal("elkioskon-logo-valido.png", PNG);

        let (bytes, extension) = validar_logo(&origen).unwrap();
        assert_eq!(bytes, PNG);
        assert_eq!(extension, "png");

        let nombre = guardar_copia_logo(&bytes, &extension).unwrap();
        assert!(nombre.starts_with("logo-"));
        assert!(nombre.ends_with(".png"));
        assert!(get_logos_dir().join(nombre).is_file());
    }

    #[test]
    fn rechaza_extension_que_no_coincide_con_el_contenido() {
        let _guard = logo_test_guard();
        let origen = archivo_temporal("elkioskon-logo-mentido.png", &[0xff, 0xd8, 0xff, 0]);

        assert!(matches!(
            validar_logo(&origen),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn rechaza_logo_mayor_a_cinco_megabytes() {
        let _guard = logo_test_guard();
        let origen = archivo_temporal("elkioskon-logo-grande.png", &vec![0; 5 * 1024 * 1024 + 1]);

        assert!(matches!(
            validar_logo(&origen),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn rechaza_ruta_inexistente() {
        let _guard = logo_test_guard();
        let origen = std::env::temp_dir().join("elkioskon-logo-inexistente.png");
        let _ = fs::remove_file(&origen);

        assert!(matches!(
            validar_logo(&origen),
            Err(AppError::PersonalizacionInvalida(_))
        ));
    }

    #[test]
    fn logo_data_url_cae_al_embedido_si_falta_el_archivo() {
        let _guard = logo_test_guard();

        let url = logo_data_url(Some("no-existe.png"));
        assert!(url.starts_with("data:image/svg+xml;base64,"));
    }
}
