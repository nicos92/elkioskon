import { getCurrentWindow } from "@tauri-apps/api/window";
import { defineStore } from "pinia";
import { ref, watch } from "vue";
import { PersonalizacionUseCase } from "../../application/usecases";
import type {
  PersonalizacionConfig,
} from "../../domain/entities";
import type { SavePersonalizacionConfigInput } from "../../domain/interfaces";
import { toErrorMessage } from "../../infrastructure/api/errorHandler";
import { personalizacionRepository } from "../../infrastructure/di";

export const usePersonalizacionStore = defineStore("personalizacion", () => {
  const personalizacionUseCase = new PersonalizacionUseCase(
    personalizacionRepository,
  );
  const config = ref<PersonalizacionConfig>({
    nombre: "El Kioskon App",
    logo_archivo: null,
    personalidad: "",
    updated_at: "",
    updated_by: null,
  });
  const logoDataUrl = ref("");
  const isLoading = ref(false);
  const error = ref<string | null>(null);
  const loaded = ref(false);
  let cargando: Promise<void> | null = null;

  async function ensureLoaded(): Promise<void> {
    if (loaded.value) return;
    if (cargando) return cargando;
    cargando = fetchConfig().finally(() => {
      cargando = null;
    });
    return cargando;
  }

  async function fetchConfig(): Promise<void> {
    isLoading.value = true;
    error.value = null;
    try {
      config.value = await personalizacionUseCase.getConfig();
      logoDataUrl.value = await personalizacionUseCase.getLogo();
      loaded.value = true;
    } catch (e) {
      error.value = toErrorMessage(e);
      loaded.value = false;
    } finally {
      isLoading.value = false;
    }
  }

  async function saveConfig(
    input: SavePersonalizacionConfigInput,
  ): Promise<boolean> {
    isLoading.value = true;
    error.value = null;
    try {
      config.value = await personalizacionUseCase.saveConfig(input);
      logoDataUrl.value = await personalizacionUseCase.getLogo();
      loaded.value = true;
      return true;
    } catch (e) {
      error.value = toErrorMessage(e);
      return false;
    } finally {
      isLoading.value = false;
    }
  }

  watch(
    () => config.value.nombre,
    (nombre) => {
      document.title = nombre;
      void getCurrentWindow().setTitle(nombre).catch(() => {});
    },
    { immediate: true },
  );

  return {
    config,
    logoDataUrl,
    isLoading,
    error,
    loaded,
    ensureLoaded,
    fetchConfig,
    saveConfig,
  };
});
