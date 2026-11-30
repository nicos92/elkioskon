# Guía para Agente de AI: Actualización de Versión, Tag de Git y Release en GitHub

## Objetivo
Preparar una nueva versión del proyecto (**Tauri 2.0 + Vue.js + Rust + SQLite**), actualizar las referencias de versión donde corresponda, generar el tag de Git y publicarlo en GitHub **únicamente cuando el usuario indique explícitamente qué versión subir**.

---

## Regla Principal (Intervención del Usuario)
- **No decidas ni inventes por tu cuenta el número de versión** (`major`, `minor`, `patch` o `prerelease`).
- Espera a que el usuario indique la versión a subir (por ejemplo: `v1.2.0`, `1.2.0` o `v0.4.1-rc.1`).
- Normaliza internamente el formato:
  - **Versión semántica (sin `v`):** `X.Y.Z` (o `X.Y.Z-etiqueta`) para archivos de manifiesto/configuración.
  - **Tag de Git:** `vX.Y.Z` (o el formato exacto que pida el usuario, manteniendo consistencia con tags previos del repositorio).
- Si el usuario no especifica una versión o la versión indicada ya existe como tag o es inválida respecto a SemVer, **detente y pídele confirmación antes de hacer commit o push**.

---

## Archivos que Debes Revisar y Modificar

Antes de modificar cualquier archivo, inspecciona el repositorio y verifica cuáles de los siguientes archivos existen y contienen la versión actual:

1. **`src-tauri/Cargo.toml`**
   - Revisar la clave `version = "X.Y.Z"` en `[package]`.
   - Actualizar al nuevo número de versión `X.Y.Z`.

2. **`src-tauri/tauri.conf.json`** (o `src-tauri/tauri.conf.json5` / variantes por entorno si existen)
   - Revisar la propiedad `"version": "X.Y.Z"`.
   - Actualizar al nuevo número de versión `X.Y.Z`.

3. **`package.json`** (en la raíz o en el directorio del frontend Vue.js)
   - Revisar `"version": "X.Y.Z"`.
   - Actualizar al nuevo número de versión `X.Y.Z` si el proyecto versiona el paquete frontend/raíz junto con la app.

4. **`src-tauri/Cargo.lock`**
   - Si se modifica `src-tauri/Cargo.toml`, verificar si `Cargo.lock` actualiza la versión del paquete local (por ejemplo, ejecutando `cargo check --manifest-path src-tauri/Cargo.toml --offline` o comprobando el bloque `[[package]]` correspondiente). No modifiques dependencias externas si no es necesario.

5. **SQLite / Migraciones / Esquema (si aplica)**
   - Revisa si el proyecto maneja versión de esquema o migraciones de base de datos SQLite (por ejemplo, `PRAGMA user_version`, tablas de migraciones o constantes de versión de BD).
   - **Solo modifica** componentes de SQLite si la nueva versión requiere una migración o cambio de esquema explícito; de lo contrario, deja la base de datos intacta.

6. **Otros archivos del repositorio**
   - Busca ocurrencias de la versión anterior en `README.md`, `CHANGELOG.md` o scripts de build/release solo si corresponde actualizarlos según la estructura del proyecto.

---

## Flujo de Ejecución Paso a Paso

### 1. Validación inicial
- Confirma la versión solicitada por el usuario.
- Verifica el estado del repositorio con `git status` y `git branch --show-current`.
- Verifica que el tag objetivo no exista ya en local ni en `origin` (`git tag -l` y `git ls-remote --tags origin`).
- Si hay cambios sin guardar no relacionados o conflictos, informa al usuario antes de continuar.

### 2. Revisión y actualización de archivos
- Lee los archivos candidatos (`src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `package.json`, y `src-tauri/Cargo.lock` si aplica).
- Muestra un resumen claro de qué archivos se modificarán y cuál era el valor anterior vs. el nuevo.
- Aplica los cambios de versión de forma exacta.

### 3. Verificación previa al commit
- Revisa el `git diff` para asegurar que solo se modificaron las líneas correspondientes a la versión (y cambios estrictamente solicitados).
- Si el entorno lo permite, ejecuta una validación rápida del backend/frontend (por ejemplo, `cargo check` en `src-tauri` o build/typecheck del frontend) para evitar dejar un tag sobre código roto.

### 4. Commit, Tag y Push a GitHub
- Prepara los archivos modificados (`git add ...`).
- Crea el commit de versión, por ejemplo:
  ```bash
  git commit -m "chore(release): bump version to vX.Y.Z"
