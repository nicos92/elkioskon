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
