# Plan 000000 — Personalización por cliente (branding)

> Convención de nombres: `NNNNNN_tema.md` (6 dígitos, guion bajo, tema en snake_case).
> Este documento es **solo el plan**; no incluye cambios de código.

## Objetivo y decisiones confirmadas

Permitir a la instancia del cliente definir **nombre de la app**, **logo** y **personalidad básica**, persistirlos en SQLite, proteger la edición con un permiso y aplicar los cambios en toda la UI.

| Decisión | Elección |
| -------- | -------- |
| Alcance visual | Global: login, sidebar, TopBar, `document.title` y título de ventana nativo |
| Estrategia del logo | Copiar a `app_data_dir/logos`, servir como **data URL** desde Rust (sin `tauri-plugin-fs` ni `assetProtocol`) |
| Personalidad | Un único campo de texto libre `personalidad` |
| Permiso | `configurar_personalizacion`, solo `admin` (lo recibe automáticamente por el seed que asigna todos los permisos) |
| Fallback | Logo embebido en el `.exe` con `include_bytes!`, usado si la ruta está vacía, el archivo no existe o falla su lectura |

---

## Paso 1 — Permiso nuevo (48 → 49)

Sincronizar **todos** estos puntos; si falta uno, fallan los tests.

1. `src-tauri/src/domain/entities/permission_code.rs`
   - Agregar variante `ConfigurarPersonalizacion`.
   - Agregar rama en `as_str()` → `"configurar_personalizacion"`.
   - Agregar entrada en `all()`.
   - Agregar el string a la lista hardcodeada del test `all_covers_seeded_permissions` (líneas ~192-252).
2. `src-tauri/src/infrastructure/database/seeds/permissions.rs`: agregar `"configurar_personalizacion"` al array `PERMISSIONS`.
3. `src/domain/entities/permissions.ts`: agregar `CONFIGURAR_PERSONALIZACION: "configurar_personalizacion"`. El helper `canConfigurarPersonalizacion()` se genera automáticamente en `usePermissions.ts`; **no escribirlo a mano**.
4. `AGENTS.md`: reemplazar las referencias a "48 permisos" por "49 permisos". `docs_consistency.rs` calcula el número desde `PermissionCode::all().len()`.
5. **No tocar** `demo_data.rs`: `gerente1` no debe recibir el permiso; `admin` ya obtiene todos desde `seeds/admin.rs`.

Verificación parcial: `cd src-tauri && cargo test permission_code` y `cargo test get_all_permissions_returns_seeded_permissions`.

---

## Paso 2 — Tabla SQLite singleton (21 → 22)

1. `src-tauri/src/infrastructure/database/schema.rs`
   - Agregar `"personalizacion_config"` a `TABLES`.
   - Agregar el DDL a `SCHEMA_SQL` (junto a `nocturno_config`, cerca del final):

```sql
CREATE TABLE IF NOT EXISTS personalizacion_config (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    nombre TEXT NOT NULL DEFAULT 'El Kioskon App',
    logo_archivo TEXT,
    personalidad TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by INTEGER
);
```

   - El test `tables_const_matches_create_statements_in_schema_sql` exige que `TABLES` y el DDL coincidan exactamente.

2. `src-tauri/src/infrastructure/database/seeds/personalizacion_config.rs` (nuevo):

```rust
pub(crate) fn seed_personalizacion_config(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT OR IGNORE INTO personalizacion_config
         (id, nombre, logo_archivo, personalidad, updated_at, updated_by)
         VALUES (1, 'El Kioskon App', NULL, '', CURRENT_TIMESTAMP, NULL)",
        [],
    )?;
    Ok(())
}
```

3. Registrar el módulo en `seeds/mod.rs` y llamarlo desde `initialize()` en `connection.rs` (junto al seed de `nocturno_config`). `initialize()` corre en el arranque y después de un restore.
4. No hace falta una función de migración: `apply_schema` usa `CREATE TABLE IF NOT EXISTS`.
5. `AGENTS.md`: "21 tablas" → "22 tablas" y documentar la tabla nueva en §7 (columnas y notas de singleton/logo).

### Compatibilidad con restauración de respaldos

`TABLES` se usa en `respaldo_repository.rs` (~líneas 180-190) para validar que la copia elegida tenga el esquema completo antes de tocar la base viva. Al pasar a 22 tablas, un respaldo creado antes de este cambio quedaría rechazado.

- **Acción**: agregar una excepción explícita en esa validación permitiendo que falte solo `personalizacion_config`; `initialize(&conn)` posterior al swap crea y siembra la tabla con valores por defecto.
- **Test**: agregar un caso en `respaldo_repository.rs` con un respaldo sin la tabla nueva y verificar que el restore termina con la fila sembrada. El test existente que compara `tablas_restauradas` con `TABLES.len()` sigue válido para respaldos completos.

---

## Paso 3 — Dominio y repositorio SQLite

1. `src-tauri/src/domain/entities/personalizacion_config.rs` (nuevo), con `Serialize`/`Deserialize`:

```rust
pub struct PersonalizacionConfig {
    pub nombre: String,
    pub logo_archivo: Option<String>,
    pub personalidad: String,
    pub updated_at: String,
    pub updated_by: Option<i64>,
}
```

2. Exportar en `domain/entities/mod.rs`.
3. `src-tauri/src/domain/repositories/personalizacion_config_repository.rs` (nuevo), con `#[cfg_attr(test, mockall::automock)]`, mismo estilo que `NocturnoConfigRepository`:

```rust
pub trait PersonalizacionConfigRepository: Send + Sync {
    fn get_config(&self) -> Result<PersonalizacionConfig, AppError>;
    fn save_config(&self, config: &PersonalizacionConfig) -> Result<(), AppError>;
}
```

4. Exportar en `domain/repositories/mod.rs`.
5. `src-tauri/src/infrastructure/repositories/personalizacion_config_repository.rs` (nuevo): `SqlitePersonalizacionConfigRepository`, bloqueando `DB` con `map_err(AppError::Internal)`.
   - `get_config`: `SELECT nombre, logo_archivo, personalidad, updated_at, updated_by FROM personalizacion_config WHERE id = 1`. Si no hay fila (base rara), devolver el valor por defecto del entity en vez de fallar.
   - `save_config`: `INSERT ... VALUES (1, ...) ON CONFLICT(id) DO UPDATE SET nombre=excluded.nombre, logo_archivo=excluded.logo_archivo, personalidad=excluded.personalidad, updated_at=excluded.updated_at, updated_by=excluded.updated_by`.
6. Exportar en `infrastructure/repositories/mod.rs`.
7. Tests inline con `let _guard = fresh_test_db();`:
   - `get_config_returns_seeded_defaults`: nombre `El Kioskon App`, `logo_archivo == None`, `personalidad == ""`.
   - `save_config_persists_and_keeps_single_row`: guardar, releer y verificar `COUNT(*) == 1`.

---

## Paso 4 — Error y servicio de aplicación

1. `src-tauri/src/infrastructure/error.rs`: agregar `PersonalizacionInvalida(String)` y sus brazos en `code()` y `user_message()` (matches exhaustivos), con mensaje en español. Agregar un test de serialización/code como los existentes.
2. `src-tauri/src/application/services/personalizacion_config_service.rs` (nuevo):
   - Estructura con `Arc<dyn PersonalizacionConfigRepository>`, `new()`, `with_repository()` para mocks (patrón `NocturnoConfigService`).
   - `get() -> Result<PersonalizacionConfig, AppError>`.
   - `validate(&PersonalizacionConfig) -> Result<(), AppError>`: nombre no vacío después de `trim()` (máx. 120 chars), personalidad máx. 2000 chars, `logo_archivo` sin separadores de ruta (`/`, `\`, `..`) para evitar path traversal; usar `PersonalizacionInvalida` con mensaje concreto.
   - `save(&PersonalizacionConfig, user_id: i64) -> Result<(), AppError>`: validar, setear `updated_at = Utc::now().to_rfc3339()` y `updated_by = Some(user_id)`, delegar al repo.
   - Tests unitarios para nombre vacío, nombre demasiado largo, logo_archivo con `..`, y guardado válido con repo mock.
3. Exportar en `application/services/mod.rs`.

### Helpers de archivo de logo (mismo servicio o módulo `logo_storage.rs`)

1. `src-tauri/src/infrastructure/database/config.rs`: agregar `get_logos_dir() -> PathBuf`.
   - Producción: `get_db_path().parent().unwrap_or(".").join("logos")`.
   - Bajo `#[cfg(test)]`: `std::env::temp_dir().join("elkioskon-test-logos")` para no ensuciar el repo; los tests limpian la carpeta al inicio.
2. `validar_logo(path: &Path) -> Result<(Vec<u8>, String), AppError>`:
   - `fs::metadata`, archivo regular, `len <= 5 * 1024 * 1024`, `fs::read`.
   - Bytes mágicos: PNG `89 50 4E 47 0D 0A 1A 0A`, JPEG `FF D8 FF`, GIF `GIF87a`/`GIF89a`, WEBP `RIFF` + `WEBP` en offset 8.
   - Extensión permitida coherente con los bytes; devolver extensión normalizada para el nombre destino y el MIME.
3. `guardar_copia_logo(bytes, ext) -> Result<String, AppError>`:
   - `create_dir_all(get_logos_dir())`, nombre `logo-<timestamp_millis>.<ext>`, `fs::write`, devolver **solo el nombre del archivo**.
   - Al reemplazar, borrar la copia anterior de forma best-effort (ignorar error de borrado).
4. Tests: archivo válido se copia; extensión mentida se rechaza; >5 MB se rechaza; ruta inexistente se rechaza.

---

## Paso 5 — Comandos Tauri

Nuevo archivo `src-tauri/src/api/commands/personalizacion_commands.rs`, con `PersonalizacionAppState { personalizacion_config_service: Mutex<PersonalizacionConfigService> }`, `Default`/`new` (idéntico a `NocturnoConfigAppState`).

### 5.1 `get_personalizacion_config`

```rust
#[tauri::command(async)]
pub fn get_personalizacion_config(
    user_id: i64,
    state: State<PersonalizacionAppState>,
) -> Result<PersonalizacionConfig, AppError>
```

- Sin `check_permission` (la marca debe verse también en login).
- `user_id` se mantiene por convención y para futura auditoría; no se usa en la lectura (evitar `noUnused`-equivalente en Rust: prefijo `_user_id` si el compilador lo pide, o usarlo en un `debug_assert`).

### 5.2 `get_logo_personalizado`

```rust
#[tauri::command(async)]
pub fn get_logo_personalizado(
    user_id: i64,
    state: State<PersonalizacionAppState>,
) -> Result<String, AppError>
```

- Devuelve un **data URL** (`data:image/png;base64,...`).
- Algoritmo: leer config → si `logo_archivo` es `Some`, armar `get_logos_dir().join(nombre)`, verificar existencia/lectura/tamaño, detectar MIME por extensión y codificar con `base64::engine::general_purpose::STANDARD`.
- Ante **cualquier** fallo (ruta vacía, archivo faltante, lectura fallida, bytes inválidos): caer al embebido, sin propagar error:

```rust
const LOGO_DEFAULT: &[u8] = include_bytes!("../../../../public/icon.svg");
// data:image/svg+xml;base64,<LOGO_DEFAULT>
```

- Ruta del `include_bytes!`: desde `src-tauri/src/api/commands/` → 4 niveles hasta la raíz del repo (`public/icon.svg`, 2,6 KB, fuente canónica de los iconos de `pnpm tauri icon`).
- Agregar `base64 = "0.22"` a `src-tauri/Cargo.toml` (dependencia directa; antes solo transitiva). `cargo add base64` actualiza `Cargo.lock`.

### 5.3 `update_personalizacion_config`

```rust
#[tauri::command(async)]
pub fn update_personalizacion_config(
    user_id: i64,
    request: SavePersonalizacionConfigRequest,
    state: State<PersonalizacionAppState>,
) -> Result<PersonalizacionConfig, AppError>
```

Donde:

```rust
#[derive(serde::Deserialize)]
pub struct SavePersonalizacionConfigRequest {
    pub nombre: String,
    pub personalidad: String,
    pub logo_path: Option<String>,
}
```

Orden estricto (evita lock anidado del `Mutex<Connection>` global):

1. `check_permission(user_id, PermissionCode::ConfigurarPersonalizacion)?` → `AppError::PermissionDenied` si no corresponde.
2. Si `logo_path` es `Some`: `validar_logo` → `guardar_copia_logo` → nuevo `logo_archivo`. Si es `None`: conservar el nombre actual.
3. Leer `antes = service.get()?`; construir `config` con `antes.logo_archivo` o el nuevo, `nombre`, `personalidad`.
4. `service.save(&config, user_id)?`.
5. Auditoría con `AuditDetail::new("personalizacion", "Identidad visual")` y `.cambio(...)` para `nombre`, `personalidad`, `logo_archivo` (como `String`/`&str`, nunca data URL); `log_audit(user_id, AuditScreen::Configuracion, AuditAction::Update, Some(detail))?`.
6. Devolver `config` actualizado para que el frontend actualice la UI sin un segundo viaje.

### 5.4 Registro

- `src-tauri/src/api/commands/mod.rs`: declare el módulo y reexporte los 3 comandos + el estado.
- `src-tauri/src/lib.rs`:
  - imports de los comandos y de `PersonalizacionAppState`;
  - `.manage(PersonalizacionAppState::new())`;
  - los 3 nombres dentro de `tauri::generate_handler!` (total 75 → 78).
- `AGENTS.md` §8: agregar 3 filas a la tabla de comandos y actualizar "75 comandos" → "78 comandos". `docs_consistency.rs` exige que cada comando registrado aparezca en §8 y que no haya filas huérfanas.

---

## Paso 6 — Capacidades y dependencias

- `dialog:allow-open` ya está en `src-tauri/capabilities/default.json`: sirve para el selector de imagen, **sin cambios**.
- No agregar `tauri-plugin-fs`, ni `assetProtocol`, ni `bundle.resources`: el backend lee/copia/serva los bytes.
- Si se usa `getCurrentWindow().setTitle(nombre)` desde el frontend, verificar en `src-tauri/gen/schemas/desktop-schema.json` si `core:default` ya incluye `core:window:allow-set-title`; si no, agregarlo a `capabilities/default.json`. `document.title` no necesita capacidades.
- `Cargo.toml`: único alto nuevo `base64`; `Cargo.lock` se actualiza con `cargo add base64`.

---

## Paso 7 — Frontend: tipos, repositorio, usecase, DI y store

1. `src/domain/entities/types.ts`: agregar y exportar desde `src/domain/entities/index.ts`:

```ts
export interface PersonalizacionConfig {
  nombre: string;
  logo_archivo: string | null;
  personalidad: string;
  updated_at: string;
  updated_by: number | null;
}
```

2. `src/domain/interfaces/personalizacionRepository.ts` (nuevo) + export en `index.ts`:

```ts
export interface IPersonalizacionRepository {
  getConfig(): Promise<PersonalizacionConfig>;
  getLogo(): Promise<string>;
  saveConfig(config: {
    nombre: string;
    personalidad: string;
    logo_path: string | null;
  }): Promise<PersonalizacionConfig>;
}
```

3. `src/infrastructure/api/personalizacionRepository.ts` (nuevo) + export en `index.ts`: `invoke` con `{ userId: getCurrentUserId() }` y `request` en snake_case (`logo_path`), siguiendo `nocturnoRepository.ts`.
4. `src/application/usecases/personalizacion.ts` (nuevo) + export en `index.ts`: usecase delgado que inyecta el repo.
5. `src/infrastructure/di.ts`: instancia única `personalizacionRepository` (fuente única, como el resto de los 16 repos).
6. `src/presentation/stores/personalizacionStore.ts` (nuevo) + export en `stores/index.ts`:
   - `config` con los mismos defaults del seed;
   - `logoDataUrl = ref("")`;
   - `isLoading`, `error`;
   - `loaded = ref(false)` y `ensureLoaded()` (idempotente: si `loaded`, no vuelve a invocar; en fallo deja los defaults y no marca `loaded` para permitir reintento);
   - `fetchConfig()` carga config + logo;
   - `saveConfig(input)` llama al usecase, asigna la config devuelta, vuelve a cargar el logo y devuelve `Promise<boolean>`;
   - mensajes de error con `toErrorMessage(e)` (`infrastructure/api/errorHandler.ts`).

---

## Paso 8 — UI de configuración (`SettingsPage.vue`)

Ubicación: nueva sección "Personalización" antes de "Aplicación" (~línea 273), reutilizando `.settings-section`, `.setting-item`, `.setting-hint`, `.btn-*`.

1. Script: importar `open` de `@tauri-apps/plugin-dialog`, `usePersonalizacionStore`, y tomar `canConfigurarPersonalizacion` de `usePermissions()`.
2. En `onMounted`, tras `getVersion()`, llamar `await personalizacionStore.fetchConfig()` (o `ensureLoaded()`); handlear error con toast.
3. Refs locales: `nombre`, `personalidad`, `logoPathSeleccionado: string | null`, `logoPreview`, `personalizacionSaving`, `personalizacionError`.
4. `seleccionarLogo()`: `open({ title, multiple: false, directory: false, filters: [{ name: "Imágenes", extensions: ["png", "jpg", "jpeg", "gif", "webp"] }] })`; si hay resultado, guardar la ruta en `logoPathSeleccionado` y generar preview local con `URL.createObjectURL` sobre un `<input type="file">` oculto o solicitando el archivo al usuario (el dialog de Tauri devuelve ruta, no `File`; si no se quiere preview previo al guardado, mostrar solo el logo actual y el nombre del archivo elegido).
5. `handleGuardarPersonalizacion()`: validación local (nombre no vacío), `saving = true`, `store.saveConfig({ nombre, personalidad, logo_path: logoPathSeleccionado })`, toast de éxito/error con el patrón de `handleSaveNocturno` (líneas 67-87), limpiar `logoPathSeleccionado` al guardar.
6. Estado "sin permiso":
   - Vista de solo lectura siempre visible (nombre, personalidad, logo con fallback).
   - Si `canConfigurarPersonalizacion()` es `true`: inputs + botón "Guardar".
   - Si es `false`: aviso visible "Sin permiso para editar la personalización. Contacte al administrador." y controles deshabilitados/ocultos.
   - El backend igualmente rechaza la escritura con `PermissionDenied`.

---

## Paso 9 — Branding global reactivo

1. Cargar la config una sola vez:
   - `personalizacionStore.ensureLoaded()` en el guard del router (`src/presentation/router/index.ts`) o en `App.vue`; debe ejecutarse también en `LoginPage.vue` antes de mostrar la marca, con defaults si falla.
2. `LoginPage.vue`: reemplazar el `<h1>` hardcodeado de la línea 46 por `personalizacionStore.config.nombre`; mostrar `logoDataUrl` como `<img>` sobre la card (mantener `/tienda-1024.png` como fondo decorativo si se decide).
3. `MainLayout.vue`: reemplazar "El Kioskon App" (líneas 122-124) y "Kioskon App" (línea 152) por el nombre del store; agregar `<img :src="logoDataUrl">` compacto en el header del sidebar (el logo embebido garantiza que nunca quede vacío).
4. `TopBar.vue`: nombre/logo compacto opcional junto al título de página (si el sidebar ya los muestra, puede omitirse para no duplicar).
5. `document.title = personalizacionStore.config.nombre` en un `watch` del store.
6. Título nativo: `await getCurrentWindow().setTitle(nombre)` dentro del mismo `watch` (import desde `@tauri-apps/api/window`); en el arranque, `tauri.conf.json` mantiene `El Kioskon App` hasta que Vue aplica el valor persistido.
7. `index.html` y `tauri.conf.json` no se editan: sus valores son estáticos de build y se sobrescriben en runtime.

---

## Paso 10 — Verificación y prueba manual

Comandos (obligatorios antes de terminar):

```bash
cd src-tauri && cargo fmt --check
cd src-tauri && cargo clippy --all-targets --all-features --locked -- -D warnings
cd src-tauri && cargo test
pnpm build
```

`pnpm build` corre `vue-tsc --noEmit && vite build` (no hay lint ni tests de frontend en el repo).

Prueba manual de humo:

1. Ingresar como `admin`, ir a Configuración, cambiar nombre, personalidad y seleccionar un PNG.
2. Guardar: verificar preview, toast, persisted data y que sidebar/login/título reflejen el cambio.
3. Cerrar sesión y volver a entrar: la config debe seguir aplicada.
4. Borrar/renombrar el archivo copiado en `app_data_dir/logos`: el logo debe caer al SVG embebido sin errores en consola.
5. Ingresar como usuario demo sin el permiso: sección en modo "sin permiso" y, si se invoca el comando directamente, `PermissionDenied`.
6. Crear un respaldo, restored y verificar que la personalización sobrevive; probar también un respaldo viejo sin la tabla (debe restaurar con defaults).

---

## Checklist de archivos

| Capa | Archivos |
| ---- | -------- |
| Permiso | `permission_code.rs`, `seeds/permissions.rs`, `permissions.ts`, `AGENTS.md` |
| DB | `schema.rs`, `seeds/personalizacion_config.rs` (nuevo), `seeds/mod.rs`, `connection.rs`, `respaldo_repository.rs` |
| Dominio | `entities/personalizacion_config.rs` (nuevo), `repositories/personalizacion_config_repository.rs` (nuevo) + `mod.rs` respectivos |
| Servicio | `services/personalizacion_config_service.rs` (nuevo), `services/mod.rs`, `error.rs`, `database/config.rs` |
| Comandos | `api/commands/personalizacion_commands.rs` (nuevo), `api/commands/mod.rs`, `lib.rs`, `Cargo.toml` |
| Frontend datos | `types.ts`, `interfaces/*`, `api/*`, `usecases/*`, `di.ts`, stores barrels |
| Frontend UI | `SettingsPage.vue`, `personalizacionStore.ts` (nuevo), `LoginPage.vue`, `MainLayout.vue`, `TopBar.vue` |
| Config Tauri | `capabilities/default.json` (solo si `set-title` no está en `core:default`) |

## Riesgos / notas

- `include_bytes!` apunta a `public/icon.svg`; si se regenera el set de iconos con `pnpm tauri icon public/icon.svg`, el default y los iconos del `.exe` siguen congruentes.
- No se almacena la ruta original del logo elegido: se guarda la copia controlada, por lo que mover/borrar el archivo del usuario no rompe la branding.
- No se usa `image` crate: los bytes mágicos bastan para validar los 4 formatos soportados.
- La lectura sin permiso es deliberada; el permiso protege únicamente la escritura, como pide el requisito.
