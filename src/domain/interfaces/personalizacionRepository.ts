import type { PersonalizacionConfig } from "../entities";

export interface SavePersonalizacionConfigInput {
  nombre: string;
  personalidad: string;
  logo_path: string | null;
}

export interface IPersonalizacionRepository {
  getConfig(): Promise<PersonalizacionConfig>;
  getLogo(): Promise<string>;
  saveConfig(
    config: SavePersonalizacionConfigInput,
  ): Promise<PersonalizacionConfig>;
}
