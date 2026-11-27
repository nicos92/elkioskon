Actúa como un ingeniero de software senior especializado en aplicaciones de escritorio con **Tauri 2.0**, **Rust**, **Vue.js** y **SQLite**.

### Contexto del proyecto

Estoy desarrollando una aplicación de escritorio multiplataforma/Windows distribuida como ejecutable (`.exe`) con:

- **Frontend:** Vue.js (Composition API / `<script setup>`).
- **Backend:** Rust con Tauri 2.0.
- **Base de datos:** SQLite (gestionada desde el backend en Rust).

### Objetivo

Implementar una funcionalidad de **personalización por cliente** que permita modificar y persistir:

1. **Nombre** de la aplicación / instancia del cliente.
2. **Logo** (mediante selección de archivo de imagen local y guardado de su ruta).
3. **Personalidad básica** (por ejemplo: tono de comunicación, estilo de respuestas o perfil operativo del asistente/sistema, según corresponda al dominio de la app).

La edición de esta configuración debe estar protegida por un **permiso**.

### Requisitos funcionales y técnicos

#### 1. Permisos y control de acceso

- Define un modelo de permisos claro (por ejemplo, rol/capacidad como `can_edit_branding` o `admin` / permiso explícito en sesión o configuración) para habilitar o bloquear la modificación de estos datos.
- Valida el permiso **tanto en el backend (Rust)** antes de ejecutar la escritura en SQLite **como en el frontend (Vue.js)** para ocultar o deshabilitar los controles de edición si el usuario no está autorizado.

#### 2. Persistencia en SQLite (Backend Rust)

- Crea o migra una tabla en SQLite para almacenar la configuración de personalización (nombre, ruta del logo, personalidad básica, metadatos de actualización).
- Expón comandos Tauri (`#[tauri::command]`) bien tipados y con manejo explícito de errores (`Result<T, String>` o un enum de error serializable):
  - Obtener la configuración actual.
  - Actualizar la configuración (verificando primero el permiso).
- Si se selecciona una nueva imagen de logo, valida que exista y sea un formato de imagen soportado, y guarda su ruta (o cópiala a un directorio controlado dentro de `app_data_dir` para evitar que se rompa si el usuario mueve o borra el archivo original—indica claramente esta decisión y hazla configurable o segura).

#### 3. Fallback de imagen por defecto embebida en el `.exe`

- Incluye una imagen de logo por defecto embebida dentro del binario compilado (`.exe`) mediante `include_bytes!` (o asset embebido en Rust/Tauri).
- Al resolver el logo para mostrarlo en la interfaz:
  1. Si existe una ruta configurada en SQLite y el archivo existe y es legible en disco, cárgalo (por ejemplo, vía asset protocol / `convertFileSrc` o convirtiéndolo/sirviéndolo de forma segura según la configuración de Tauri 2.0).
  2. Si la ruta está vacía, el archivo no existe o falla su lectura, **usa automáticamente la imagen por defecto embebida en el `.exe`** sin romper la aplicación.

#### 4. Interfaz en Vue.js

- Crea una vista o componente de configuración de personalización en Vue.js que permita:
  - Visualizar el nombre actual, el logo (con fallback automático al logo por defecto) y la personalidad básica activa.
  - Editar el nombre y la personalidad básica, y seleccionar un archivo de imagen para el logo (usando el plugin de diálogo de Tauri 2.0 si aplica).
  - Aplicar los cambios de forma reactiva en la UI tras guardar en SQLite.
  - Mostrar un estado claro de "sin permiso" si el usuario actual no tiene autorización para editar.

### Forma de trabajo esperada

- **Procede de forma incremental, paso a paso**, sin volcar de golpe todo el código de todas las capas si aún no hemos definido detalles del esquema actual o del sistema de permisos.
- Empieza proponiendo el **diseño de datos (SQLite), el modelo de permisos y los comandos/tipos en Rust**, indicando qué plugins o capacidades (`capabilities` / `permissions`) de Tauri 2.0 se requieren.
- Pregunta o señala supuestos mínimos solo cuando sea necesario para adaptar el código a la estructura exacta del proyecto.
