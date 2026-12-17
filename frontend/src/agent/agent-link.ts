import { fromHtml as el, q, setText } from './dom';
import type { DockDeps, Link } from './link';
import { recheckStreams } from './sse';

type Choice = 'deny' | 'once' | 'always';

interface Question {
  id: string;
  tool: string;
  who: string;
  question: string;
  always: boolean;
  asked: number;
}

interface WindowState {
  epoch: number;
  changed: boolean;
  consent: Question | null;
}

const GUARD_MS = 1000;

export class AgentLink {
  private epoch = -1;
  private readonly dialog: HTMLElement;
  private readonly title: HTMLElement;
  private readonly detail: HTMLElement;
  private readonly buttons: HTMLButtonElement[];
  private readonly alwaysButton: HTMLButtonElement;
  private busy = false;
  private current = '';
  private answered = new Set<string>();
  private timer = 0;
  private guard = 0;
  private alerting = false;
  onChange: (() => void) | null = null;
  shouldWait: () => boolean = () => false;

  constructor(overlay: HTMLElement, private readonly link: Link, private readonly deps: DockDeps) {
    const t = deps.t;
    this.dialog = el(`<div class="ff-consent" role="alertdialog" aria-modal="true" aria-labelledby="ff-consent-title" hidden>
<div class="ff-consent-card"><h2 id="ff-consent-title"></h2><p class="ff-consent-detail"></p>
<div class="ff-consent-actions"><button type="button" class="ff-btn" data-choice="deny">${t('Decline')}</button><button type="button" class="ff-btn" data-choice="once">${t('Allow')}</button><button type="button" class="ff-btn is-primary" data-choice="always">${t('Always for this tool')}</button></div></div>
</div>`);
    this.title = q(this.dialog, '#ff-consent-title');
    this.detail = q(this.dialog, '.ff-consent-detail');
    this.buttons = Array.from(this.dialog.querySelectorAll<HTMLButtonElement>('button[data-choice]'));
    this.alwaysButton = q(this.dialog, 'button[data-choice="always"]') as HTMLButtonElement;
    for (const b of this.buttons) b.addEventListener('click', () => void this.answer(b.dataset.choice as Choice));
    overlay.append(this.dialog);
  }

  start(): void {
    if (this.timer) return;
    void this.tick();
    this.timer = window.setInterval(() => void this.tick(), 900);
  }

  stop(): void {
    window.clearInterval(this.timer);
    window.clearTimeout(this.guard);
    this.timer = 0;
    this.attention(false);
    this.dialog.remove();
  }

  private attention(on: boolean): void {
    if (this.alerting === on || !('__TAURI_INTERNALS__' in window)) return;
    this.alerting = on;
    void import('@tauri-apps/api/window')
      .then((m) => m.getCurrentWindow().requestUserAttention(on ? m.UserAttentionType.Critical : null))
      .catch(() => undefined);
  }

  private async tick(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const response = await fetch(this.link.url(`/api/mcp/window?since=${this.epoch}`), { method: 'POST', cache: 'no-store' });
      if (!response.ok) return;
      const state = (await response.json()) as WindowState;
      if (state.changed && !this.shouldWait()) {
        const first = this.epoch === -1;
        this.epoch = state.epoch;
        if (!first) this.onChange?.();
      }
      this.show(state.consent);
    } catch (err) {
      if (err instanceof TypeError) recheckStreams();
      return;
    } finally {
      this.busy = false;
    }
  }

  private show(consent: Question | null): void {
    if (consent && this.answered.has(consent.id)) return;
    if (!consent) {
      this.current = '';
      this.dialog.hidden = true;
      this.attention(false);
      return;
    }
    if (consent.id === this.current) return;
    this.current = consent.id;
    setText(this.title, this.deps.t('Allow an outside agent to edit patterns?'));
    setText(this.detail, `${consent.who}. ${this.deps.t('An agent connected over MCP wants to run')} ${consent.question}`);
    this.alwaysButton.hidden = !consent.always;
    this.hold();
    this.dialog.hidden = false;
    this.attention(true);
  }

  private hold(): void {
    for (const b of this.buttons) b.disabled = true;
    window.clearTimeout(this.guard);
    this.guard = window.setTimeout(() => { for (const b of this.buttons) b.disabled = false; }, GUARD_MS);
  }

  private async answer(choice: Choice): Promise<void> {
    const id = this.current;
    if (!id || this.buttons.some((b) => b.disabled)) return;
    this.answered.add(id);
    this.current = '';
    this.dialog.hidden = true;
    this.attention(false);
    await fetch(this.link.url('/api/mcp/consent'), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id, choice }) }).catch(() => undefined);
  }
}
