# Plan 000001 — Componente de tarjetas de estadísticas en Home

> Convención de nombres: `NNNNNN_tema.md` (6 dígitos, guion bajo, tema en snake_case).
> Este documento es **solo el plan**; no incluye cambios de código.

## Objetivo y decisiones confirmadas

Extraer las seis tarjetas repetidas de `HomePage.vue` (`.stat-card`) a un componente reutilizable y agregar un enlace de navegación al módulo del que proviene cada dato.

| Decisión | Elección |
| -------- | -------- |
| Alcance de los enlaces | **Solo las 6 tarjetas**. Los paneles "Stock Bajo" y "Categorías y Sub Categorías" quedan sin enlace |
| Sin permiso de ver | La tarjeta se renderiza como `div` (sin `RouterLink`); se conserva el valor enmascarado `"—"` |
| Ubicación del componente | `src/presentation/components/ui/StatCard.vue`, junto a los demás componentes genéricos de UI |
| Ubicación de los tipos | `src/presentation/components/ui/types/statCard.types.ts`, en un subdirectorio `types/` para no mezclar `.vue` con `.types.ts` |
| Iconos | Se trasladan los SVG actuales al componente, sin cambiar trazos ni colores |
| Estado de la página | La página sigue siendo la única fuente de datos: arma un array de tarjetas con `computed` y el componente solo las renderiza |

No hay cambios de permisos, rutas, backend ni documentación: las seis rutas ya existen en `src/presentation/router/index.ts` y el guard ya valida sus permisos, por lo que `docs_consistency.rs` no se ve afectado.

---

## Paso 1 — Tipos compartidos

Crear `src/presentation/components/ui/types/statCard.types.ts` (subdirectorio `types/` para separar los tipos de los componentes; convención `camelCase.types.ts` de `AGENTS.md`, §4):

```ts
import type { RouteLocationRaw } from "vue-router";

export type StatCardTone = "primary" | "success" | "warning" | "danger";

export type StatCardIcon =
  | "articulos"
  | "usuarios"
  | "proveedores"
  | "ventas"
  | "categorias"
  | "subCategorias";

export interface StatCardProps {
  label: string;
  value: string | number;
  icon: StatCardIcon;
  tone?: StatCardTone;
  sub?: string;
  /** Presente solo cuando el usuario puede ver el módulo. */
  to?: RouteLocationRaw;
}
```

- No usar `any`. El tipo `RouteLocationRaw` permite pasar `{ name: "articulos" }` como en `MainLayout.vue`.
- Los tipos se importan desde este archivo tanto en el componente como en `HomePage.vue`, para poder tipar el `computed` sin declararlos dos veces.

---

## Paso 2 — Componente `StatCard.vue`

Crear `src/presentation/components/ui/StatCard.vue` con `<script setup lang="ts">`, siguiendo el estilo de `PageHeader.vue` y `SearchBar.vue`.

### 2.1 Script

```ts
import { computed } from "vue";
import { RouterLink } from "vue-router";
import type { StatCardProps } from "./types/statCard.types";

const props = defineProps<StatCardProps>();

const linkAttrs = computed(() => (props.to ? { to: props.to } : {}));
```

- Root dinámico con `<component :is="props.to ? RouterLink : 'div'" v-bind="linkAttrs">`. Así el markup interior se escribe una sola vez y no se filtra un atributo `to` inválido en un `div`.
- Clase de raíz: `stat-card`, más `stat-card--link` cuando `props.to` existe.

### 2.2 Template

Estructura a extraer literalmente de `HomePage.vue`:

```vue
<component
    :is="props.to ? RouterLink : 'div'"
    v-bind="linkAttrs"
    class="stat-card"
    :class="{ 'stat-card--link': !!props.to }"
>
    <div class="stat-icon" :class="props.tone ?? 'primary'">
        <!-- SVG elegido por props.icon -->
    </div>
    <div class="stat-info">
        <span class="stat-value">{{ props.value }}</span>
        <span class="stat-label">{{ props.label }}</span>
        <span v-if="props.sub" class="stat-sub">{{ props.sub }}</span>
    </div>
</component>
```

- Los seis SVG se copian **tal cual** desde `HomePage.vue` (mismos `viewBox`, `stroke`, `stroke-width`, `path`/`circle`/`line`) y se seleccionan con una cadena `v-if` / `v-else-if` sobre `props.icon`:
  - `articulos` → cubo (`M21 16V8a2 2 0 ...`).
  - `usuarios` → grupo de personas (4 trazos).
  - `proveedores` → camión (3 trazos + 2 círculos).
  - `ventas` → signo de dólar (2 trazos).
  - `categorias` → carpeta (1 trazo).
  - `subCategorias` → carpeta con signo más (3 trazos).
- Conservar `stroke="currentColor"` para que las variantes `.stat-icon.primary/.success/.warning/.danger` sigan coloreando el icono.

### 2.3 Estilos

Mover desde `HomePage.vue` a `<style scoped>` del componente:

- `.stat-card` (background, padding, border-radius, box-shadow, flex, gap) + `color: var(--color-text)` y `box-sizing: border-box`.
- `.stat-icon` y las cuatro variantes de tono.
- `.stat-info`, `.stat-value`, `.stat-label`, `.stat-sub`.

Agregar únicamente los estilos de la variante enlace:

- `.stat-card--link { text-decoration: none; transition: ... }`.
- `.stat-card--link:hover` con un realce sutil (por ejemplo `box-shadow` más fuerte o `transform: translateY(-1px)`), usando variables CSS del proyecto.
- `.stat-card--link:focus-visible { outline: 2px solid var(--color-primary); outline-offset: 2px; }`.

No cambiar tamaños ni espaciados: el grid de la página ya define el ancho de cada tarjeta.

---

## Paso 3 — `HomePage.vue`: script

1. Importar el componente y los tipos:

```ts
import StatCard from "../components/ui/StatCard.vue";
import type { StatCardProps } from "../components/ui/types/statCard.types";
```

2. Mantener sin cambios: `authStore`, el destructuring de `usePermissions()`, `homeStore`, `onMounted(fetchStats)` y todos los `computed` de totales (líneas 21-31).

3. Mantener la función `stat(hasPermission, value)` (líneas 33-35): sigue siendo la única responsable de mostrar `"—"` sin permiso.

4. Reemplazar el uso directo de los totales en el template por un `computed` que arme las seis tarjetas:

```ts
const statCards = computed<StatCardProps[]>(() => [
  {
    label: "Artículos",
    value: stat(canViewArticulos(), totalArticulos.value),
    icon: "articulos",
    tone: "primary",
    sub: canViewArticulos() ? `${articulosConStock.value} con stock` : undefined,
    to: canViewArticulos() ? { name: "articulos" } : undefined,
  },
  // ...resto de tarjetas
]);
```

Mapeo completo (el orden debe ser el actual):

| Tarjeta | `icon` | `tone` | `value` | `sub` (solo con permiso) | Helper | Ruta |
| ------- | ------ | ------ | ------- | ------------------------ | ------ | ---- |
| Artículos | `articulos` | `primary` | `stat(canViewArticulos(), totalArticulos)` | `${articulosConStock} con stock` | `canViewArticulos` | `{ name: "articulos" }` |
| Usuarios | `usuarios` | `success` | `stat(canViewUsers(), totalUsuarios)` | `${usuariosActivos} activos · ${usuariosInactivos} inactivos` | `canViewUsers` | `{ name: "users" }` |
| Proveedores | `proveedores` | `warning` | `stat(canViewProveedores(), totalProveedores)` | ninguno | `canViewProveedores` | `{ name: "proveedores" }` |
| Ventas | `ventas` | `danger` | `stat(canViewVentas(), ventasDelDia)` | `Hoy · $${totalVentasDelDia.toFixed(2)}` | `canViewVentas` | `{ name: "ventas" }` |
| Categorías | `categorias` | `primary` | `stat(canViewCategorias(), totalCategorias)` | ninguno | `canViewCategorias` | `{ name: "categorias" }` |
| Sub Categorías | `subCategorias` | `warning` | `stat(canViewSubCategorias(), totalSubCategorias)` | ninguno | `canViewSubCategorias` | `{ name: "sub-categorias" }` |

Reglas del array:

- El `sub` se calcula con el mismo `v-if` que había en el template: si no hay permiso, es `undefined` y el componente no renderiza `.stat-sub`.
- El `to` se calcula con el mismo helper: si no hay permiso, es `undefined` y el componente renderiza un `div` (decisión confirmada). No hace falta un `check_permission` adicional: el guard del router ya protege las rutas.
- Los nombres de ruta son los declarados en `src/presentation/router/index.ts`; no usar paths literales.

---

## Paso 4 — `HomePage.vue`: template y estilos

1. Reemplazar las seis líneas `<div class="stat-card"> ... </div>` (actuales L67-235) por:

```vue
<StatCard v-for="card in statCards" :key="card.label" v-bind="card" />
```

Dentro de `<div class="stats-cards">`, que se conserva igual.

2. No tocar los dos paneles `.card.full-width` (Stock Bajo y Categorías y Sub Categorías): tablas, listas, estados vacíos y sus estilos quedan intactos.

3. En `<style scoped>`, **eliminar** únicamente:

- `.stat-card`
- `.stat-icon` y `.stat-icon.primary`, `.stat-icon.success`, `.stat-icon.warning`, `.stat-icon.danger`
- `.stat-info`
- `.stat-value`
- `.stat-label`
- `.stat-sub`

4. **Conservar** `.home-page`, `h1`, `p`, `.loading`, `.stats-cards`, `.card*`, `.categories-list`, `.category-item`, `.subcategories`, `.subcategory-tag`, `.no-subcategories`, `.table-container`, `.low-stock-table`, `.quantity-cell`, `.config-card`, `.card-link` y `.empty-state`.

> `.config-card` y `.card-link` ya están sin uso en el template actual, pero no se eliminan en este plan para no mezclar refactors.

---

## Paso 5 — Verificación

Comandos (obligatorio antes de terminar; no hacen falta comandos de Rust porque el backend no se toca):

```bash
pnpm build
```

`pnpm build` ejecuta `vue-tsc --noEmit && vite build`; es la única verificación de tipos/lint del frontend según `AGENTS.md` §3 y §10.

Prueba manual de humo con `pnpm dev`:

1. Ingresar como `admin`: las seis tarjetas muestran sus valores reales, los SVGs conservan su color y las seis son clicables.
2. Hacer clic en cada tarjeta: navega a artículos, usuarios, proveedores, ventas, categorías y sub categorías respectivamente.
3. Verificar que el hover/foco de las tarjetas enlazadas es visible y que no aparece subrayado de `<a>`.
4. Ingresar como usuario demo sin uno de esos permisos: esa tarjeta muestra `"—"`, no muestra el `sub` y **no es clicable**; el resto funciona igual.
5. Comprobar que los paneles "Stock Bajo" y "Categorías y Sub Categorías" siguen como antes (sin enlace nuevo).

---

## Checklist de archivos

| Acción | Archivos |
| ------ | -------- |
| Nuevo | `src/presentation/components/ui/types/statCard.types.ts` |
| Nuevo | `src/presentation/components/ui/StatCard.vue` |
| Modificado | `src/presentation/pages/HomePage.vue` |
| Sin cambios | `src/presentation/router/index.ts`, `src/presentation/composables/usePermissions.ts`, `src/presentation/stores/homeStore.ts`, `AGENTS.md`, `src-tauri/**` |

## Riesgos / notas

- Si los SVG se reescriben en vez de copiarse, cambia el aspecto actual: trasladar los trazos exactos del archivo original.
- `stat()` devuelve un `string`; el componente acepta `string | number`, así que no hace falta convertir los totales.
- Los componentes `ui/` no tienen un barrel de exports: importar `StatCard` directamente por su ruta relativa, igual que se hace con `PageHeader` y `DataTable`.
- No agregar helpers a `usePermissions.ts`: los que se usan (`canViewArticulos`, `canViewUsers`, etc.) ya se generan automáticamente desde `PERMISSIONS`.
- La enmascaración `"—"` se mantiene en la página, no en el componente, para que `StatCard` siga siendo presentacional y reutilizable.
                                                                                                                                                   