import { invoke } from "@tauri-apps/api/core";
import type { PersonalizacionConfig } from "../../domain/entities";
import type {
  IPersonalizacionRepository,
  SavePersonalizacionConfigInput,
} from "../../domain/interfaces";
import { getCurrentUserId } from "../utils/currentUser";

export class PersonalizacionApiRepository implements IPersonalizacionRepository {
  async getConfig(): Promise<PersonalizacionConfig> {
    return await invoke<PersonalizacionConfig>("get_personalizacion_config", {
      userId: getCurrentUserId(),
    });
  }

  async getLogo(): Promise<string> {
    return await invoke<string>("get_logo_personalizado", {
      userId: getCurrentUserId(),
    });
  }

  async saveConfig(
    config: SavePersonalizacionConfigInput,
  ): Promise<PersonalizacionConfig> {
    return await invoke<PersonalizacionConfig>("update_personalizacion_config", {
      userId: getCurrentUserId(),
      request: {
        nombre: config.nombre,
        personalidad: config.personalidad,
        logo_path: config.logo_path,
      },
    });
  }
}
