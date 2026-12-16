import { el, patchList, q, setText, setValue } from './dom';
import { t } from './i18n';
import { loadProviders, providerModels, saveProviders, type ProviderState } from './providers';

export const OLLAMA_LABEL = 'Ollama';

export function mountOllama(host: HTMLElement): void {
  const root = el(`<div class="ff-ma">
    <p class="ff-note ff-ma-now" role="status"></p>
    <div class="ff-ollama"><label class="ff-ollama-row"><span>Address</span><input class="ff-input" type="url" spellcheck="false"></label><label class="ff-ollama-row"><span>Model</span><select class="ff-input" data-native></select></label></div>
    <div class="ff-ma-ask"><button class="ff-btn is-primary" type="button">Load Models</button></div>
  </div>`);
  const said = q<HTMLElement>(root, '.ff-ma-now');
  const address = q<HTMLInputElement>(root, 'input');
  const pick = q<HTMLSelectElement>(root, 'select');
  const load = q<HTMLButtonElement>(root, 'button');
  address.setAttribute('aria-label', 'Address');
  pick.setAttribute('aria-label', 'Model');
  host.appendChild(root);
  let state: ProviderState | null = null;
  const fail = (err: unknown): void => setText(said, err instanceof Error ? err.message : String(err));
  const fill = (models: string[]): void => patchList(pick, models, { key: (m) => m, create: () => document.createElement('option'), update: (node, m) => { const o = node as HTMLOptionElement; if (o.value !== m) { o.value = m; o.textContent = m; } } });

  const paint = (s: ProviderState): void => {
    state = s;
    const o = s.providers.list.find((p) => p.id === 'ollama');
    if (!o) return;
    setValue(address, o.base_url);
    if (o.model && !Array.from(pick.options).some((x) => x.value === o.model)) fill([...Array.from(pick.options).map((x) => x.value), o.model]);
    setValue(pick, o.model);
    setText(said, s.providers.active === 'ollama' && o.model ? `Ollama, ${o.model}` : '');
  };

  const store = (change: { base_url?: string; model?: string }, active: boolean): Promise<ProviderState | void> => {
    if (!state) return Promise.resolve();
    const list = state.providers.list.map((p) => (p.id === 'ollama' ? { ...p, ...change } : p));
    return saveProviders({ providers: { active: active ? 'ollama' : state.providers.active, list } }).then((s) => { paint(s); return s; }, fail);
  };

  load.addEventListener('click', () => {
    void store({ base_url: address.value.trim() }, false).then((s) => {
      if (!s) return;
      return providerModels('ollama').then((models) => {
        fill(models);
        setText(said, models.length ? t('Models loaded') : t('The provider listed no models'));
      }, fail);
    });
  });
  pick.addEventListener('change', () => { if (pick.value) void store({ base_url: address.value.trim(), model: pick.value }, true); });
  document.addEventListener('ff:providers', (e) => paint((e as CustomEvent<ProviderState>).detail));
  void loadProviders().then(paint, fail);
}
