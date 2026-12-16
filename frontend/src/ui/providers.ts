import { serviceUrl } from '../engine/service';
import { el, patchList, q, setDisabled, setHidden, setText, setValue } from './dom';
import { t } from './i18n';

export interface Provider { id: string; kind: 'preset' | 'custom'; name: string; base_url: string; model: string; key_ref: string }
export interface Preset { id: string; name: string; base_url: string; local: boolean }
export interface KeyView { id: string; present: boolean; last4: string | null; kept: 'keychain' | 'file' | null; error: string | null }
export interface ProviderState { providers: { active: string; list: Provider[] }; assistant: { enabled: boolean }; keys: KeyView[]; keys_note: string | null; presets: Preset[] }
export interface AssistantReply { text: string; steps: Array<{ tool: string; command: string; ok: boolean }>; provider: string; model: string }

export const PROVIDERS_EVENT = 'ff:providers';

async function send<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const r = await fetch(serviceUrl(path), { method, cache: 'no-store', headers: body === undefined ? undefined : { 'Content-Type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) });
  if (!r.ok) {
    let detail = r.statusText;
    try { const got = (await r.json()) as { detail?: unknown }; if (typeof got.detail === 'string') detail = got.detail; } catch { detail = r.statusText; }
    throw new Error(detail || `The engine answered ${r.status}`);
  }
  return (await r.json()) as T;
}

const told = (s: ProviderState): ProviderState => { document.dispatchEvent(new CustomEvent(PROVIDERS_EVENT, { detail: s })); return s; };

export const loadProviders = (): Promise<ProviderState> => send<ProviderState>('/api/providers');
export const saveProviders = async (patch: { providers?: ProviderState['providers']; assistant?: { enabled: boolean } }): Promise<ProviderState> => told(await send<ProviderState>('/api/providers', 'PUT', patch));
export const setProviderKey = async (id: string, key: string): Promise<ProviderState> => told(await send<ProviderState>('/api/providers/key', 'POST', { id, key }));
export const providerModels = async (id: string): Promise<string[]> => (await send<{ models: Array<{ id: string }> }>(`/api/providers/models?id=${encodeURIComponent(id)}`)).models.map((m) => m.id);
export const askAssistant = (question: string): Promise<AssistantReply> => send<AssistantReply>('/api/assistant', 'POST', { question });

function field(label: string, input: HTMLElement): HTMLElement {
  const row = el('<label class="cv-field"><span></span></label>');
  setText(q(row, 'span'), label);
  row.appendChild(input);
  return row;
}

export function providerSettings(): HTMLElement[] {
  let state: ProviderState | null = null;
  let models: string[] = [];
  const on = el<HTMLInputElement>('<input type="checkbox">');
  const onRow = el('<label class="cv-field cv-toggle-row"><span></span><span class="cv-toggle"></span></label>');
  setText(q(onRow, 'span'), 'Turn on the Model Assistant');
  q(onRow, '.cv-toggle').append(on, el('<span class="cv-toggle-track"><span class="cv-toggle-knob"></span></span>'));
  const pick = el<HTMLSelectElement>('<select class="cv-input" aria-label="Provider"></select>');
  const name = el<HTMLInputElement>('<input class="cv-input" type="text" spellcheck="false" maxlength="80" aria-label="Name">');
  const address = el<HTMLInputElement>('<input class="cv-input" type="url" spellcheck="false" aria-label="Address">');
  const model = el<HTMLInputElement>('<input class="cv-input" type="text" spellcheck="false" list="ffb-provider-models" aria-label="Model">');
  const listed = el<HTMLDataListElement>('<datalist id="ffb-provider-models"></datalist>');
  const key = el<HTMLInputElement>('<input class="cv-input" type="password" autocomplete="off" spellcheck="false" aria-label="Key">');
  const keySaid = el('<p class="cv-note cv-provider-key" role="status"></p>');
  const said = el('<p class="cv-note cv-provider-said" role="status"></p>');
  const btn = (label: string): HTMLButtonElement => { const b = el<HTMLButtonElement>('<button class="cv-btn" type="button"></button>'); setText(b, label); return b; };
  const loadModels = btn('Load Models'), saveKey = btn('Save Key'), clearKey = btn('Clear Key'), add = btn('Add Your Own Provider'), remove = btn('Remove This Provider');
  const nameRow = field('Name', name);
  const row = (...nodes: HTMLElement[]): HTMLElement => { const r = el('<div class="cv-provider-row"></div>'); r.append(...nodes); return r; };

  const current = (): Provider | undefined => state?.providers.list.find((p) => p.id === pick.value);
  const preset = (p: Provider | undefined): Preset | undefined => state?.presets.find((x) => x.id === p?.id);
  const say = (text: string): void => setText(said, text);
  const fail = (err: unknown): void => say(err instanceof Error ? err.message : String(err));

  const paint = (s: ProviderState): void => {
    state = s;
    on.checked = s.assistant.enabled;
    patchList(pick, s.providers.list, {
      key: (p) => p.id,
      create: () => document.createElement('option'),
      update: (node, p) => { const o = node as HTMLOptionElement; if (o.value !== p.id) o.value = p.id; setText(o, p.name || p.id); },
    });
    setValue(pick, s.providers.active);
    const p = current();
    if (!p) return;
    const local = p.kind === 'custom' || !!preset(p)?.local;
    setHidden(nameRow, p.kind !== 'custom');
    setHidden(remove, p.kind !== 'custom');
    setValue(name, p.name);
    setValue(address, p.base_url);
    address.readOnly = !local;
    setValue(model, p.model);
    const k = s.keys.find((x) => x.id === p.id);
    setText(keySaid, k?.error ? k.error : !k?.present ? (s.keys_note || t('No key saved')) : k.kept === 'keychain' ? `${t('Key saved in the system keychain')}${k.last4 ? ` (${k.last4})` : ''}` : `${t('Key saved encrypted in the data folder')}${k.last4 ? ` (${k.last4})` : ''}`);
    setDisabled(clearKey, !k?.present);
  };

  const store = async (change: (p: Provider, list: Provider[]) => void, active?: string): Promise<void> => {
    if (!state) return;
    const list = state.providers.list.map((p) => ({ ...p }));
    const p = list.find((x) => x.id === (active ?? pick.value));
    if (p) change(p, list);
    try {
      paint(await saveProviders({ providers: { active: active ?? pick.value, list } }));
      say('');
    } catch (err) { fail(err); }
  };

  on.addEventListener('change', () => { void saveProviders({ assistant: { enabled: on.checked } }).then(paint, fail); });
  pick.addEventListener('change', () => { models = []; listed.replaceChildren(); void store(() => undefined); });
  name.addEventListener('change', () => { void store((p) => { p.name = name.value.trim(); }); });
  address.addEventListener('change', () => { if (!address.readOnly) void store((p) => { p.base_url = address.value.trim(); }); });
  model.addEventListener('change', () => { void store((p) => { p.model = model.value.trim(); }); });
  loadModels.addEventListener('click', () => {
    const p = current();
    if (!p) return;
    say(t('Asking the provider for its models'));
    void providerModels(p.id).then((got) => {
      models = got;
      patchList(listed, models, { key: (m) => m, create: () => document.createElement('option'), update: (node, m) => { const o = node as HTMLOptionElement; if (o.value !== m) o.value = m; } });
      say(models.length ? t('Models loaded') : t('The provider listed no models'));
    }, fail);
  });
  saveKey.addEventListener('click', () => {
    const p = current();
    if (!p || !key.value.trim()) return;
    void setProviderKey(p.id, key.value).then((s) => { key.value = ''; paint(s); say(''); }, fail);
  });
  clearKey.addEventListener('click', () => { const p = current(); if (p) void setProviderKey(p.id, '').then(paint, fail); });
  add.addEventListener('click', () => {
    if (!state) return;
    const used = new Set(state.providers.list.map((p) => p.id));
    let n = 1;
    while (used.has(`custom-${n}`)) n++;
    const id = `custom-${n}`;
    const list = [...state.providers.list, { id, kind: 'custom' as const, name: `${t('Provider')} ${n}`, base_url: '', model: '', key_ref: `provider:${id}` }];
    void saveProviders({ providers: { active: id, list } }).then(paint, fail);
  });
  remove.addEventListener('click', () => {
    const p = current();
    if (!state || p?.kind !== 'custom') return;
    const list = state.providers.list.filter((x) => x.id !== p.id);
    void setProviderKey(p.id, '').catch(() => undefined).then(() => saveProviders({ providers: { active: list[0]?.id ?? '', list } })).then(paint, fail);
  });
  document.addEventListener(PROVIDERS_EVENT, (e) => { const s = (e as CustomEvent<ProviderState>).detail; if (s !== state) paint(s); });

  const refresh = (): void => { void loadProviders().then(paint, fail); };
  refresh();
  const note = el('<p class="cv-note"></p>');
  setText(note, 'Keys stay in the system keychain, or encrypted in the data folder where there is none, and are sent only to the provider they belong to.');
  return [onRow, field('Provider', pick), nameRow, field('Address', address), row(field('Model', model), loadModels), listed, row(field('Key', key), saveKey, clearKey), keySaid, row(add, remove), said, note];
}
