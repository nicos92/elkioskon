<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRouter } from "vue-router";
import { getVersion } from "@tauri-apps/api/app";
import { save, open } from "@tauri-apps/plugin-dialog";

import { useAuthStore, useRespaldoStore } from "../stores";
import { useNocturnoStore } from "../stores/nocturnoStore";
import { useThemeStore } from "../stores/themeStore";
import { useToasts } from "../composables/useToasts";
import { useConfirm } from "../composables/useConfirm";
import { usePermissions } from "../composables/usePermissions";
import PersonalizacionSection from "../components/PersonalizacionSection.vue";
import { formatBytes } from "../utils/format";
import { guardarRutaRespaldoPrevio } from "../utils/restauracion";

const router = useRouter();

const authStore = useAuthStore();
const themeStore = useThemeStore();
const nocturnoStore = useNocturnoStore();
const respaldoStore = useRespaldoStore();
const { success: toastSuccess, error: toastError } = useToasts();
const { confirm } = useConfirm();
const { canConfigurarRecargoNocturno, canGestionarRespaldos } = usePermissions();

const appVersion = ref("");

function nombreRespaldoSugerido(): string {
  const ahora = new Date();
  const dosDigitos = (n: number) => String(n).padStart(2, "0");
  const sello = [
    ahora.getFullYear(),
    dosDigitos(ahora.getMonth() + 1),
    dosDigitos(ahora.getDate()),
  ].join("-");
  const hora = `${dosDigitos(ahora.getHours())}-${dosDigitos(
    ahora.getMinutes(),
  )}-${dosDigitos(ahora.getSeconds())}`;
  return `respaldo-el-kioskon-${sello}_${hora}.db`;
}

function fechaRespaldo(iso: string): string {
  const fecha = new Date(iso);
  if (Number.isNaN(fecha.getTime())) {
    return iso;
  }
  return fecha.toLocaleString("es-AR");
}

onMounted(async () => {
    try {
        appVersion.value = await getVersion();
    } catch {
        appVersion.value = "0.5.0";
    }
    if (canConfigurarRecargoNocturno()) {
        await nocturnoStore.fetchConfig();
        nocturnoActivo.value = nocturnoStore.config.activo;
        nocturnoInicio.value = nocturnoStore.config.hora_inicio;
        nocturnoFin.value = nocturnoStore.config.hora_fin;
    }
    if (canGestionarRespaldos()) {
        await respaldoStore.fetchInfo();
    }
});

async function handleSaveNocturno() {
    nocturnoError.value = null;
    if (nocturnoInicio.value === nocturnoFin.value) {
        nocturnoError.value = "Las horas de inicio y fin no pueden ser iguales.";
        return;
    }

    nocturnoSaving.value = true;
    const ok = await nocturnoStore.saveConfig({
        activo: nocturnoActivo.value,
        hora_inicio: nocturnoInicio.value,
        hora_fin: nocturnoFin.value,
    });
    nocturnoSaving.value = false;

    if (ok) {
        toastSuccess("Precios por turno guardados correctamente.");
    } else {
        toastError(nocturnoStore.error || "No se pudo guardar la configuración de turnos.");
    }
}

const showPasswordModal = ref(false);
const currentPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const isSaving = ref(false);
const formError = ref<string | null>(null);

const nocturnoActivo = ref(false);
const nocturnoInicio = ref("22:00");
const nocturnoFin = ref("06:00");
const nocturnoSaving = ref(false);
const nocturnoError = ref<string | null>(null);

// El store tiene un único `isLoading` para las dos operaciones, así que el
// botón que hay que mostrar como en progreso se lleva aparte.
const respaldoPendiente = ref<"crear" | "restaurar" | null>(null);

const theme = computed({
    get: () => themeStore.mode,
    set: (value) => themeStore.setMode(value),
});

function openPasswordModal() {
    formError.value = null;
    currentPassword.value = "";
    newPassword.value = "";
    confirmPassword.value = "";
    showPasswordModal.value = true;
}

async function handleChangePassword() {
    formError.value = null;
    if (!currentPassword.value || !newPassword.value) {
        formError.value = "Complete todos los campos.";
        return;
    }
    if (newPassword.value !== confirmPassword.value) {
        formError.value = "Las contraseñas no coinciden.";
        return;
    }

    isSaving.value = true;
    const success = await authStore.changeOwnPassword(
        currentPassword.value,
        newPassword.value,
    );
    isSaving.value = false;

    if (!success) {
        formError.value =
            authStore.error || "No se pudo cambiar la contraseña.";
        return;
    }

    showPasswordModal.value = false;
    toastSuccess("Contraseña cambiada correctamente.");
    authStore.logout();
    router.push({ name: "login", query: { passwordChanged: "1" } });
}

function handleLogout() {
    authStore.logout();
    router.push({ name: "login" });
}

async function handleRespaldo() {
    try {
        const destino = await save({
            title: "Guardar copia de la base de datos",
            defaultPath: nombreRespaldoSugerido(),
            filters: [{ name: "Base de datos SQLite", extensions: ["db"] }],
        });
        if (!destino) {
            return;
        }

        respaldoPendiente.value = "crear";
        const ok = await respaldoStore.crearRespaldo(destino);
        if (ok) {
            await respaldoStore.fetchInfo();
            toastSuccess("Copia de seguridad generada correctamente.");
        } else {
            toastError(
                respaldoStore.error ||
                    "No se pudo generar la copia de seguridad.",
            );
        }
    } catch {
        toastError("No se pudo generar la copia de seguridad.");
    } finally {
        respaldoPendiente.value = null;
    }
}

async function handleRestaurar() {
    let seleccion: string | string[] | null;
    try {
        seleccion = await open({
            title: "Seleccionar copia de seguridad",
            multiple: false,
            directory: false,
            filters: [
                { name: "Base de datos SQLite", extensions: ["db", "sqlite"] },
            ],
        });
    } catch {
        toastError("No se pudo abrir el selector de archivos.");
        return;
    }
    if (!seleccion) {
        return;
    }
    const origen = Array.isArray(seleccion) ? seleccion[0] : seleccion;

    const confirmado = await confirm({
        title: "Restaurar copia de seguridad",
        message: `Se reemplazarán todos los datos actuales por los de ${origen}. Antes de hacerlo se guarda una copia automática de los datos actuales en la carpeta de esa copia, por si necesitás volver atrás.`,
        confirmText: "Restaurar",
        variant: "danger",
    });
    if (!confirmado) {
        return;
    }

    respaldoPendiente.value = "restaurar";
    let restaurado: boolean;
    try {
        restaurado = await respaldoStore.restaurarRespaldo(origen);
    } finally {
        respaldoPendiente.value = null;
    }
    if (!restaurado) {
        toastError(
            respaldoStore.error ||
                "No se pudo restaurar la copia de seguridad.",
        );
        return;
    }

    // La ruta real la devuelve el backend y no siempre es la carpeta elegida
    // (si no admitía escritura, la copia previa se hizo junto a la base), así
    // que se muestra la que se obtuvo y no la que se pidió.
    const rutaPrevia =
        respaldoStore.ultimaRestauracion?.ruta_respaldo_previo ?? null;
    guardarRutaRespaldoPrevio(rutaPrevia);
    if (rutaPrevia) {
        toastSuccess(`Copia restaurada. Tus datos anteriores quedaron en: ${rutaPrevia}`);
    }

    // La copia restaurada puede no tener el usuario con el que se entró ni
    // sus permisos, así que la sesión se da por terminada.
    authStore.logout();
    router.push({ name: "login", query: { restaurado: "1" } });
}
</script>

<template>
    <div class="settings-page">
        <h1>Configuración</h1>

        <div class="settings-section">
            <h3>Cuenta</h3>
            <div class="setting-item">
                <span class="setting-label">Usuario:</span>
                <span class="setting-value">{{
                    authStore.user?.username
                }}</span>
            </div>
            <div class="setting-item">
                <span class="setting-label">Estado:</span>
                <span class="setting-value">{{
                    authStore.user?.active ? "Activo" : "Inactivo"
                }}</span>
            </div>
            <div class="setting-item">
                <button
                    @click="openPasswordModal"
                    class="btn-secondary"
                >
                    Cambiar contraseña
                </button>
            </div>
        </div>

        <PersonalizacionSection />

        <div class="settings-section">
            <h3>Aplicación</h3>
            <div class="setting-item">
                <span class="setting-label">Versión:</span>
                <span class="setting-value">{{ appVersion }}</span>
            </div>
            <div class="setting-item">
                <span class="setting-label">Tema:</span>
                <select v-model="theme" class="setting-select">
                    <option value="light">Claro</option>
                    <option value="dark">Oscuro</option>
                    <option value="system">Sistema</option>
                </select>
            </div>
        </div>

        <div v-if="canConfigurarRecargoNocturno()" class="settings-section">
            <h3>Precios por turno</h3>
            <div class="setting-item">
                <label class="setting-label">
                    <input
                        v-model="nocturnoActivo"
                        type="checkbox"
                        class="nocturno-checkbox"
                    />
                    Activar precios diferenciados por horario nocturno
                </label>
            </div>
            <p class="setting-hint">
                La ganancia aplicada se toma de la configuración de cada
                artículo (ganancia diurna / nocturna). Si el porcentaje del
                turno es 0, se usa la ganancia general.
            </p>
            <div class="nocturno-grid">
                <div class="form-group">
                    <label>Hora de inicio</label>
                    <input v-model="nocturnoInicio" type="time" />
                </div>
                <div class="form-group">
                    <label>Hora de fin</label>
                    <input v-model="nocturnoFin" type="time" />
                </div>
            </div>
            <div v-if="nocturnoError" class="error-message">
                {{ nocturnoError }}
            </div>
            <div class="modal-actions">
                <button
                    type="button"
                    @click="handleSaveNocturno"
                    class="btn-primary"
                    :disabled="nocturnoSaving || nocturnoStore.isLoading"
                >
                    {{ nocturnoSaving ? "Guardando..." : "Guardar" }}
                </button>
            </div>
        </div>

        <div v-if="canGestionarRespaldos()" class="settings-section">
            <h3>Copia de seguridad</h3>
            <p class="setting-hint">
                La copia incluye todos los datos: artículos, stock, ventas,
                clientes, usuarios y configuración. Guárdala en un pendrive o en
                la nube antes de formatear la computadora.
            </p>
            <div
                v-if="respaldoStore.info"
                class="setting-item"
            >
                <span class="setting-label">Base de datos:</span>
                <span
                    class="setting-value path-value"
                    :title="respaldoStore.info.ruta_base_datos"
                >
                    {{
                        respaldoStore.info.ruta_base_datos
                    }}
                </span>
            </div>
            <div
                v-if="respaldoStore.info"
                class="setting-item"
            >
                <span class="setting-label">Tamaño actual:</span>
                <span class="setting-value">
                    {{
                        formatBytes(
                            respaldoStore.info.tamano_base_datos_bytes,
                        )
                    }}
                </span>
            </div>
            <div
                v-if="respaldoStore.ultimoRespaldo"
                class="setting-item"
            >
                <span class="setting-label">Último respaldo:</span>
                <span
                    class="setting-value path-value"
                    :title="respaldoStore.ultimoRespaldo.ruta"
                >
                    {{
                        formatBytes(
                            respaldoStore.ultimoRespaldo.tamano_bytes,
                        )
                    }}
                    el {{
                        fechaRespaldo(respaldoStore.ultimoRespaldo.generado_en)
                    }}
                </span>
            </div>
            <div class="modal-actions">
                <button
                    type="button"
                    @click="handleRespaldo"
                    class="btn-primary"
                    :disabled="respaldoPendiente !== null"
                >
                    {{
                        respaldoPendiente === "crear"
                            ? "Generando..."
                            : "Generar copia de seguridad"
                    }}
                </button>
            </div>
            <div class="respaldo-restore">
                <p class="setting-hint">
                    También podés volver atrás en el tiempo restaurando una
                    copia anterior. Se reemplazan todos los datos actuales
                    (artículos, stock, ventas, clientes, usuarios y
                    configuración), así que antes de hacerlo se guarda una
                    copia automática de los datos de ahora, en la misma carpeta
                    que la base de datos. Al terminar vas a tener que volver a
                    iniciar sesión con los datos que quedaron en la copia.
                </p>
                <div class="modal-actions">
                    <button
                        type="button"
                        @click="handleRestaurar"
                        class="btn-danger-outline"
                        :disabled="respaldoPendiente !== null"
                    >
                        {{
                            respaldoPendiente === "restaurar"
                                ? "Restaurando..."
                                : "Restaurar copia de seguridad"
                        }}
                    </button>
                </div>
            </div>
        </div>

        <div class="settings-section">
            <h3>Sesión</h3>
            <button @click="handleLogout" class="btn-danger">
                Cerrar Sesión
            </button>
        </div>

        <div
            v-if="showPasswordModal"
            class="modal-overlay"
            @click.self="showPasswordModal = false"
        >
            <div class="modal">
                <h2>Cambiar contraseña</h2>
                <form @submit.prevent="handleChangePassword">
                    <div class="form-group">
                        <label>Contraseña actual</label>
                        <input
                            v-model="currentPassword"
                            type="password"
                            required
                        />
                    </div>
                    <div class="form-group">
                        <label>Nueva contraseña</label>
                        <input v-model="newPassword" type="password" required />
                    </div>
                    <div class="form-group">
                        <label>Repetir nueva contraseña</label>
                        <input
                            v-model="confirmPassword"
                            type="password"
                            required
                        />
                    </div>
                    <div v-if="formError" class="error-message">
                        {{ formError }}
                    </div>
                    <div class="modal-actions">
                        <button
                            type="button"
                            @click="showPasswordModal = false"
                            class="btn-secondary"
                        >
                            Cancelar
                        </button>
                        <button
                            type="submit"
                            class="btn-primary"
                            :disabled="isSaving"
                        >
                            {{ isSaving ? "Guardando..." : "Guardar" }}
                        </button>
                    </div>
                </form>
            </div>
        </div>
    </div>
</template>

<style scoped>
.settings-page {
    padding: 2rem;
    max-width: 100%;
    background: var(--color-bg);
    min-height: 100%;
}

h1 {
    margin: 0 0 2rem;
}

.settings-section {
    background: var(--color-surface);
    padding: 1.5rem;
    border-radius: 12px;
    box-shadow: 0 2px 8px rgba(var(--color-shadow-rgb), 0.1);
    margin-bottom: 1.5rem;
}

.settings-section h3 {
    margin: 0 0 1rem;
    padding-bottom: 0.5rem;
    border-bottom: 1px solid var(--color-border);
}

.setting-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0.75rem 0;
}

.setting-label {
    color: var(--color-text-muted);
}

.setting-value {
    font-weight: 500;
}

.setting-hint {
    color: var(--color-text-muted);
    font-size: 0.85rem;
    margin: 0.5rem 0;
}

.path-value {
    font-family: ui-monospace, "Cascadia Mono", Consolas, monospace;
    font-size: 0.8rem;
    max-width: 60%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
}

.setting-select {
    padding: 0.5rem 1rem;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    background-image: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='12' height='8' viewBox='0 0 12 8'><path d='M1 1l5 5 5-5' fill='none' stroke='%236b7280' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'/></svg>");
    background-repeat: no-repeat;
    background-position: right 0.75rem center;
    padding-right: 2.5rem;
}

.btn-danger {
    background: var(--color-danger);
    color: white;
    border: none;
    padding: 0.75rem 1.5rem;
    border-radius: 6px;
    cursor: pointer;
}

.btn-danger:hover {
    background: var(--color-danger-dark);
}

.btn-secondary {
    background: var(--color-surface-2);
    color: var(--color-text);
    border: none;
    padding: 0.75rem 1.5rem;
    border-radius: 6px;
    cursor: pointer;
}

.btn-primary {
    background: var(--color-primary);
    color: var(--color-on-primary);
    border: none;
    padding: 0.75rem 1.5rem;
    border-radius: 6px;
    cursor: pointer;
}

.btn-primary:hover:not(:disabled) {
    background: var(--color-secondary);
}

.btn-primary:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}

.respaldo-restore {
    margin-top: 1.5rem;
    padding-top: 1rem;
    border-top: 1px solid var(--color-border);
}

.respaldo-restore .setting-hint {
    margin: 0.5rem 0 0;
}

.btn-danger-outline {
    background: transparent;
    color: var(--color-danger);
    border: 1px solid var(--color-danger);
    padding: 0.75rem 1.5rem;
    border-radius: 6px;
    cursor: pointer;
}

.btn-danger-outline:hover:not(:disabled) {
    background: var(--color-danger);
    color: white;
}

.btn-danger-outline:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}

.modal-overlay {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
}

.modal {
    background: var(--color-surface);
    padding: 2rem;
    border-radius: 12px;
    width: 100%;
    max-width: 400px;
}

.modal h2 {
    margin: 0 0 1.5rem;
}

.form-group {
    margin-bottom: 1rem;
}

.form-group label {
    display: block;
    margin-bottom: 0.5rem;
}

.form-group input[type="password"] {
    width: 100%;
    padding: 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
}

.nocturno-checkbox {
    width: auto;
    margin-right: 0.5rem;
    accent-color: var(--color-primary);
}

.nocturno-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 1rem;
    margin: 1rem 0;
}

.nocturno-grid input {
    width: 100%;
    padding: 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    box-sizing: border-box;
}

.modal-actions {
    display: flex;
    gap: 1rem;
    justify-content: flex-end;
    margin-top: 1.5rem;
}

.error-message {
    color: var(--color-danger);
    margin-bottom: 1rem;
}

</style>
