// Metadata for the engineering experiment. This catalog is separate from the
// Ollama worker and exposes neither a model client nor a login operation.
import { createModels } from "@earendil-works/pi-ai"
import { openaiProvider } from "@earendil-works/pi-ai/providers/openai"
import { openaiCodexProvider } from "@earendil-works/pi-ai/providers/openai-codex"
import { githubCopilotProvider } from "@earendil-works/pi-ai/providers/github-copilot"

const subscriptions = [
  {
    id: "openai", plan: "ChatGPT Plus", label: "ChatGPT",
    roles: ["architecture", "complex engineering", "debugging"],
    factory: openaiProvider,
  },
  {
    id: "github-copilot", plan: "GitHub Copilot", label: "GitHub Copilot",
    roles: ["implementation", "refactoring", "alternative models"],
    factory: githubCopilotProvider,
  },
  {
    id: "openai-codex", plan: "ChatGPT Plus", label: "Codex",
    roles: [], // Separate Pi route to Codex. No desktop access or implied delegation.
    factory: openaiCodexProvider,
  },
] as const

export async function subscriptionCatalog() {
  const models = createModels({
    authContext: { env: async () => undefined, fileExists: async () => false },
  })
  const entries = []
  for (const { factory, ...entry } of subscriptions) {
    const provider = factory()
    const oauth = provider.auth.oauth
    if (provider.id !== entry.id || !oauth?.isSubscription || typeof oauth.login !== "function") {
      throw Error("Pi subscription provider mismatch")
    }
    // Omit API-key/ambient auth entirely, including paid API fallbacks.
    models.setProvider({ ...provider, auth: { oauth } })
    if (await models.getAuth(entry.id) || (await models.getAvailable(entry.id)).length) {
      throw Error("unexpected account in offline catalog")
    }
    entries.push({
      ...entry, auth: "oauth", scope: "AARVAK Development",
      enabled: false, fallback: false,
    } as const)
  }
  return entries
}
