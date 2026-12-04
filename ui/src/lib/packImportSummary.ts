import type { PackImportReport } from "../api/commands";
import type { t as translate } from "../i18n/t";

/** What an import says: the collection it landed as, and (Gemini's review,
 * S-27) how many network sources arrived held, each waiting for its Retry. */
export function packImportSummary(t: typeof translate, r: PackImportReport): string {
  const imported = t("workspace-pack-imported", {
    name: r.collectionName,
    scenes: r.sceneCount,
    relinked: r.relinked,
    external: r.external,
  });
  return r.held > 0 ? `${imported} ${t("workspace-pack-held", { held: r.held })}` : imported;
}
