import { ask, bridge } from './android';
import { el, patchList, q, setHidden, setText } from './dom';
import { t } from './i18n';

export const TERMUX_LABEL = 'Termux agents';

interface Agent { id: string; program: string; label: string }
interface State { installed: boolean; permitted: boolean; answered: boolean; agents: Agent[]; steps: string[]; note: string }

export function mountTermux(host: HTMLElement): void {
  const root = el(`<div class="ff-ma">
    <p class="ff-note ff-termux-lead"></p>
    <p class="ff-note ff-ma-now" role="status"></p>
    <div class="ff-termux-body"><ol class="ff-termux-steps" hidden></ol><div class="ff-termux-agents"></div></div>
    <div class="ff-ma-ask"><button class="ff-btn" type="button" data-a="allow" hidden></button><button class="ff-btn" type="button" data-a="again"></button></div>
  </div>`);
  const said = q<HTMLElement>(root, '.ff-ma-now');
  const steps = q<HTMLOListElement>(root, '.ff-termux-steps');
  const list = q<HTMLElement>(root, '.ff-termux-agents');
  const allow = q<HTMLButtonElement>(root, '[data-a="allow"]');
  const again = q<HTMLButtonElement>(root, '[data-a="again"]');
  setText(q(root, '.ff-termux-lead'), t('Claude Code, Codex, OpenCode and Grok Build run on this device inside Termux. Each one Termux has gets a Start button here.'));
  setText(allow, t('Allow Running Commands in Termux'));
  setText(again, t('Check Again'));
  host.appendChild(root);
  const b = bridge();

  const paint = (st: State | null): void => {
    if (!st) { setText(said, b ? t('Asking Termux which agents it has') : t('This window is not inside FormFabric for Android.')); return; }
    const none = st.answered && !st.agents.length ? t('Termux answered, and none of Claude Code, Codex, OpenCode or Grok Build is installed in it.') : '';
    setText(said, !st.installed ? t('Termux is not installed. Install it from F-Droid or GitHub, then check again.') : st.note || none);
    setHidden(steps, !st.installed || !st.steps.length);
    patchList(steps, st.steps, { key: (s) => s, create: () => document.createElement('li'), update: (node, s) => setText(node, s) });
    setHidden(allow, !st.installed || st.permitted);
    patchList(list, st.agents, {
      key: (a) => a.id,
      create: (a) => {
        const go = el<HTMLButtonElement>('<button class="ff-btn is-primary" type="button"></button>');
        go.addEventListener('click', () => {
          if (b) void ask((token) => b.termuxStart(token, a.id), 20000).then((ok) => setText(said, ok ? `${a.label}: ${t('opened in Termux')}` : `${a.label}: ${t('Termux did not start it')}`));
        });
        return go;
      },
      update: (node, a) => setText(node, `${t('Start')} ${a.label}`),
    });
  };

  const probe = (): void => {
    paint(null);
    if (!b) return;
    void ask((token) => b.termuxProbe(token), 20000).then((text) => {
      try { paint(JSON.parse(text) as State); } catch { paint({ installed: true, permitted: true, answered: false, agents: [], steps: [], note: t('Termux did not answer the check.') }); }
    });
  };
  allow.addEventListener('click', () => { if (b) void ask((token) => b.termuxAllow(token)).then(probe); });
  again.addEventListener('click', probe);
  probe();
}
