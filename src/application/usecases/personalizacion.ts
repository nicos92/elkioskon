import type { PersonalizacionConfig } from "../../domain/entities";
import type {
  IPersonalizacionRepository,
  SavePersonalizacionConfigInput,
} from "../../domain/interfaces";

export class PersonalizacionUseCase {
  constructor(private repository: IPersonalizacionRepository) {}

  async getConfig(): Promise<PersonalizacionConfig> {
    return await this.repository.getConfig();
  }

  async getLogo(): Promise<string> {
    return await this.repository.getLogo();
  }

  async saveConfig(
    config: SavePersonalizacionConfigInput,
  ): Promise<PersonalizacionConfig> {
    return await this.repository.saveConfig(config);
  }
}
