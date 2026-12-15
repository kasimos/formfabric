import { q, setClass, setHidden, setTitle } from './dom';
import { icon } from './icons';

export type TitlebarMode = 'own' | 'desktop' | 'mac' | 'none';

const inTauri = (): boolean => '__TAURI_INTERNALS__' in window;
const isMac = (): boolean => /Mac/.test(navigator.platform);
const EDGES = ['North', 'South', 'East', 'West', 'NorthEast', 'NorthWest', 'SouthEast', 'SouthWest'] as const;

export function titlebarMode(): TitlebarMode {
  if (!inTauri()) return 'none';
  if (isMac()) return 'mac';
  return (window as Window & { __FFB_TITLEBAR__?: string }).__FFB_TITLEBAR__ === 'desktop' ? 'desktop' : 'own';
}

export const wantsOverlayTitleBar = (): boolean => titlebarMode() === 'mac';

export const canChooseTitlebar = (): boolean => inTauri() && /Linux/.test(navigator.platform) && !/Android/.test(navigator.userAgent);

type Win = ReturnType<typeof import('@tauri-apps/api/window').getCurrentWindow>;

export class CaptionButtons {
  private readonly box = document.createElement('div');
  private win: Promise<Win> | null = null;
  private mode: TitlebarMode = titlebarMode();
  private on = false;
  private maximized = false;

  constructor(private readonly header: HTMLElement) {
    this.box.className = 'cv-caption';
    this.box.hidden = this.mode !== 'own';
    this.box.innerHTML =
      `<button class="cv-caption-btn" type="button" data-cap="min" title="Minimize" aria-label="Minimize">${icon('capMin', 16)}</button>` +
      `<button class="cv-caption-btn" type="button" data-cap="max" title="Maximize" aria-label="Maximize"><span class="cv-cap-ic" data-ic="max">${icon('capMax', 16)}</span><span class="cv-cap-ic" data-ic="restore" hidden>${icon('capRestore', 16)}</span></button>` +
      `<button class="cv-caption-btn is-close" type="button" data-cap="close" title="Close" aria-label="Close">${icon('close', 16)}</button>`;
    header.append(this.box);
    if (this.mode === 'mac') {
      for (const n of [header, ...header.querySelectorAll('.cv-tb-doc, .cv-tb-app, .cv-zoom, .cv-title-tools')]) n.setAttribute('data-tauri-drag-region', '');
    }
    if (this.mode === 'own' || this.mode === 'desktop') this.edges();
    this.box.addEventListener('click', (e) => {
      const b = e.target instanceof Element ? e.target.closest<HTMLElement>('[data-cap]') : null;
      if (b) void this.act(b.dataset.cap ?? '');
    });
    header.addEventListener('pointerdown', (e) => { if (this.on && e.button === 0 && this.empty(e) && e.detail === 1) void this.use((w) => w.startDragging()); });
    header.addEventListener('dblclick', (e) => { if (this.on && this.empty(e)) void this.act('max'); });
    window.addEventListener('resize', () => { if (this.on) void this.look(); });
    this.sync();
  }

  get active(): boolean { return this.on; }

  desktopTitlebar(): boolean { return this.mode === 'desktop'; }

  async useDesktopTitlebar(on: boolean): Promise<void> {
    if (!canChooseTitlebar() || (this.mode !== 'own' && this.mode !== 'desktop')) return;
    try {
      const core = await import('@tauri-apps/api/core');
      const got = await core.invoke<{ mode: TitlebarMode }>('titlebar_set', { desktop: on });
      if (got.mode === 'own' || got.mode === 'desktop') this.mode = got.mode;
    } catch { return; }
    this.sync();
  }

  sync(): void {
    const want = this.mode === 'own';
    const root = document.documentElement;
    setClass(root, 'has-desktop-titlebar', this.mode === 'desktop');
    if (want === this.on) return;
    this.on = want;
    setHidden(this.box, !want);
    setClass(root, 'has-caption-buttons', want);
    if (want) void this.look();
  }

  private edges(): void {
    const box = document.createElement('div');
    box.className = 'cv-edges';
    box.setAttribute('aria-hidden', 'true');
    for (const edge of EDGES) {
      const grip = document.createElement('div');
      grip.className = 'cv-edge';
      grip.dataset.edge = edge;
      grip.addEventListener('mousedown', (e) => {
        if (e.button !== 0 || !this.on || this.maximized) return;
        e.preventDefault();
        void this.use((w) => w.startResizeDragging(edge));
      });
      box.appendChild(grip);
    }
    document.body.appendChild(box);
  }

  private empty(e: Event): boolean {
    const t = e.target;
    return t === this.header || (t instanceof HTMLElement && (t.classList.contains('cv-menubar') || t.classList.contains('cv-zoom')));
  }

  private async use<T>(run: (w: Win) => Promise<T>): Promise<T | undefined> {
    try {
      this.win ??= import('@tauri-apps/api/window').then((m) => m.getCurrentWindow());
      return await run(await this.win);
    } catch { return undefined; }
  }

  private async act(what: string): Promise<void> {
    if (what === 'min') await this.use((w) => w.minimize());
    else if (what === 'max') { await this.use((w) => w.toggleMaximize()); await this.look(); }
    else if (what === 'close') await this.use((w) => w.close());
  }

  private async look(): Promise<void> {
    const now = !!(await this.use((w) => w.isMaximized()));
    if (now === this.maximized && this.box.dataset.shown) return;
    this.maximized = now;
    this.box.dataset.shown = '1';
    setClass(document.documentElement, 'is-maximized', now);
    const b = q<HTMLElement>(this.box, '[data-cap="max"]');
    setHidden(q<HTMLElement>(b, '[data-ic="max"]'), now);
    setHidden(q<HTMLElement>(b, '[data-ic="restore"]'), !now);
    setTitle(b, now ? 'Restore' : 'Maximize');
    b.setAttribute('aria-label', now ? 'Restore' : 'Maximize');
  }
}
