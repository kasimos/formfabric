export type FormFactor = 'desktop' | 'tablet' | 'phone';

interface Platform { os?: string; form?: string; keyboard?: boolean }
export interface AndroidBridge {
  save(token: string, path: string, name: string, mime: string): void;
  termuxProbe(token: string): void;
  termuxAllow(token: string): void;
  termuxStart(token: string, id: string): void;
}

type Holder = Window & { __FORM_PLATFORM__?: Platform; FormfabricAndroid?: AndroidBridge; __formfabricAndroidDone?: (token: string, text: string) => void; __formfabricOpen?: (paths: string[]) => void };

const holder = window as Holder;
const waiting = new Map<string, (text: string) => void>();
let serial = 0;

export const onAndroid = (): boolean => holder.__FORM_PLATFORM__?.os === 'android';

export function formFactor(): FormFactor {
  const form = holder.__FORM_PLATFORM__?.form;
  return form === 'desktop' || form === 'tablet' ? form : 'phone';
}

export const bridge = (): AndroidBridge | null => (onAndroid() ? holder.FormfabricAndroid ?? null : null);

export function ask(send: (token: string) => void, limit = 120000): Promise<string> {
  const token = `t${++serial}`;
  return new Promise<string>((resolve) => {
    const timer = window.setTimeout(() => { waiting.delete(token); resolve(''); }, limit);
    waiting.set(token, (text) => { window.clearTimeout(timer); resolve(text); });
    send(token);
  });
}

const MIME: Record<string, string> = { ffbrc: 'application/x-formfabric', dxf: 'image/vnd.dxf', json: 'application/json', png: 'image/png', svg: 'image/svg+xml', pdf: 'application/pdf', glb: 'model/gltf-binary', gltf: 'model/gltf+json', obj: 'model/obj', fbx: 'application/octet-stream', abc: 'application/octet-stream', usd: 'application/octet-stream', usda: 'application/octet-stream', usdc: 'application/octet-stream', zip: 'application/zip' };

export async function saveOutside(path: string): Promise<string> {
  const b = bridge();
  if (!b) return '';
  const name = path.split(/[\\/]/).pop() ?? 'garment';
  const ext = name.includes('.') ? name.split('.').pop()!.toLowerCase() : '';
  return ask((token) => b.save(token, path, name, MIME[ext] ?? 'application/octet-stream'));
}

export function startAndroid(open: (paths: string[]) => void): void {
  if (!onAndroid()) return;
  const root = document.documentElement;
  holder.__formfabricAndroidDone = (token, text) => { const done = waiting.get(token); waiting.delete(token); done?.(text); };
  holder.__formfabricOpen = (paths) => { if (Array.isArray(paths)) open(paths.filter((p) => typeof p === 'string')); };
  window.addEventListener('form-platform', () => {
    const form = formFactor();
    if (root.getAttribute('data-form') !== form) root.setAttribute('data-form', form);
  });
}
