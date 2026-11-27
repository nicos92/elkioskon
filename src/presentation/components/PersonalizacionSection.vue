<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { usePermissions } from "../composables/usePermissions";
import { useToasts } from "../composables/useToasts";
import { usePersonalizacionStore } from "../stores";
import { toErrorMessage } from "../../infrastructure/api/errorHandler";

const personalizacionStore = usePersonalizacionStore();
const { canConfigurarPersonalizacion } = usePermissions();
const { success: toastSuccess, error: toastError } = useToasts();

const nombre = ref("");
const personalidad = ref("");
const logoPathSeleccionado = ref<string | null>(null);
const guardando = ref(false);
const errorLocal = ref<string | null>(null);

const puedeEditar = computed(() => canConfigurarPersonalizacion());
const nombreArchivoSeleccionado = computed(() => {
  const ruta = logoPathSeleccionado.value;
  return ruta ? (ruta.split(/[\\/]/).pop() ?? ruta) : "";
});

watch(
  () => [personalizacionStore.config.nombre, personalizacionStore.config.personalidad] as const,
  ([nombreGuardado, personalidadGuardada]) => {
    nombre.value = nombreGuardado;
    personalidad.value = personalidadGuardada;
  },
  { immediate: true },
);

onMounted(() => {
  void personalizacionStore.ensureLoaded();
});

async function seleccionarLogo() {
  try {
    const seleccionado = await open({
      title: "Seleccionar logo",
      multiple: false,
      directory: false,
      filters: [
        {
          name: "Imágenes",
          extensions: ["png", "jpg", "jpeg", "gif", "webp"],
        },
      ],
    });
    if (typeof seleccionado === "string") {
      logoPathSeleccionado.value = seleccionado;
    }
  } catch (e) {
    toastError(toErrorMessage(e));
  }
}

async function guardar() {
  errorLocal.value = null;
  if (!nombre.value.trim()) {
    errorLocal.value = "El nombre no puede estar vacío.";
    return;
  }

  guardando.value = true;
  const ok = await personalizacionStore.saveConfig({
    nombre: nombre.value,
    personalidad: personalidad.value,
    logo_path: logoPathSeleccionado.value,
  });
  guardando.value = false;

  if (ok) {
    logoPathSeleccionado.value = null;
    toastSuccess("Personalización guardada correctamente.");
  } else {
    toastError(personalizacionStore.error ?? "No se pudo guardar la personalización.");
  }
}
</script>

<template>
  <div class="settings-section">
    <h3>Personalización</h3>
    <div class="personalizacion-contenido">
      <div class="logo-actual">
        <img
          v-if="personalizacionStore.logoDataUrl"
          :src="personalizacionStore.logoDataUrl"
          :alt="`Logo de ${personalizacionStore.config.nombre}`"
          class="logo-imagen"
        />
        <span v-else class="setting-hint">Cargando logo...</span>
      </div>

      <div class="personalizacion-campos">
        <div class="setting-item">
          <span class="setting-label">Nombre:</span>
          <span v-if="!puedeEditar" class="setting-value">{{
            personalizacionStore.config.nombre
          }}</span>
          <input
            v-else
            v-model="nombre"
            type="text"
            maxlength="120"
            class="setting-input"
            :disabled="guardando"
          />
        </div>

        <div class="setting-item">
          <span class="setting-label">Personalidad:</span>
          <span v-if="!puedeEditar" class="setting-value">{{
            personalizacionStore.config.personalidad || "-"
          }}</span>
          <textarea
            v-else
            v-model="personalidad"
            maxlength="2000"
            rows="3"
            class="setting-input"
            :disabled="guardando"
          ></textarea>
        </div>

        <p v-if="!puedeEditar" class="setting-hint">
            Sin permiso para editar la personalización. Contacte al
            administrador.
        </p>

        <template v-if="puedeEditar">
          <p class="setting-hint">
            El logo se guarda dentro de la aplicación. Se aceptan PNG, JPEG,
            GIF y WEBP de hasta 5 MB.
          </p>
          <div class="modal-actions">
            <button
              type="button"
              @click="seleccionarLogo"
              class="btn-secondary"
              :disabled="guardando"
            >
              Seleccionar logo
            </button>
            <button
              type="button"
              @click="guardar"
              class="btn-primary"
              :disabled="guardando || !nombre.trim()"
            >
              {{ guardando ? "Guardando..." : "Guardar" }}
            </button>
          </div>
          <p v-if="nombreArchivoSeleccionado" class="setting-hint">
            Logo seleccionado: {{ nombreArchivoSeleccionado }}
          </p>
        </template>

        <p v-if="errorLocal" class="error-message">{{ errorLocal }}</p>
        <p
          v-if="puedeEditar && personalizacionStore.error"
          class="error-message"
        >
          {{ personalizacionStore.error }}
        </p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.personalizacion-contenido {
    display: flex;
    gap: 1.5rem;
    align-items: flex-start;
}

.logo-actual {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 96px;
    height: 96px;
    flex-shrink: 0;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface-2);
}

.logo-imagen {
    max-width: 80px;
    max-height: 80px;
    object-fit: contain;
}

.personalizacion-campos {
    flex: 1;
    min-width: 0;
}

.setting-input {
    width: 100%;
    padding: 0.5rem 0.75rem;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    box-sizing: border-box;
    resize: vertical;
}

@media (max-width: 640px) {
    .personalizacion-contenido {
        flex-direction: column;
        gap: 1rem;
    }
}
</style>
