export const providers = {
  freellmapi: 'FreeLLMAPI',
  'openai-codex': 'Pi · ChatGPT via OpenAI Codex',
  'github-copilot': 'Pi · GitHub Copilot subscription'
}
export function routeOf(model) {
  return model?.digest?.startsWith('pi:') ? model.digest.slice(3) : 'ollama'
}
export function accessRequest(text) {
  const match = text.trim().match(/^(?:\/access\s+|bernard,?\s+(?:please\s+)?(?:change|set|switch)\s+(?:(?:this|the|my)\s+)?(?:(?:chat|galaxy|data|access|privacy|level)\s+)*(?:to\s+)?)(public|internal|confidential|restricted)[.!]?$/i)
  return match?.[1].toLowerCase()
}
export function permits(route, level) {
  return route === 'ollama' ? ['public','internal','confidential'].includes(level)
    : Object.hasOwn(providers,route) && level === 'public'
}
