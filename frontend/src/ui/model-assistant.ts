import { el, q, setDisabled, setHidden, setText } from './dom';
import { t } from './i18n';
import { askAssistant, loadProviders, PROVIDERS_EVENT, type ProviderState } from './providers';

export const MODEL_ASSISTANT_LABEL = 'Model Assistant';

export function mountModelAssistant(host: HTMLElement, openProviders: () => void): void {
  const root = el(`<div class="ff-ma">
    <div class="ff-ma-off" hidden><p class="ff-note"></p><button class="ff-btn is-primary" type="button" data-a="providers"></button></div>
    <p class="ff-note ff-ma-now" role="status"></p>
    <div class="ff-ma-log" role="log" aria-live="polite"></div>
    <form class="ff-ma-ask"><input class="ff-input" type="text" spellcheck="true" maxlength="8000"><button class="ff-btn is-primary" type="submit"></button></form>
  </div>`);
  const off = q<HTMLElement>(root, '.ff-ma-off');
  const now = q<HTMLElement>(root, '.ff-ma-now');
  const log = q<HTMLElement>(root, '.ff-ma-log');
  const form = q<HTMLFormElement>(root, '.ff-ma-ask');
  const input = q<HTMLInputElement>(form, 'input');
  const send = q<HTMLButtonElement>(form, 'button');
  setText(q(off, 'p'), t('The Model Assistant is off. Turn it on in Preferences, Providers.'));
  setText(q(off, 'button'), t('Open Providers'));
  setText(send, t('Ask'));
  input.placeholder = t('Ask the Model Assistant to change the garment');
  input.setAttribute('aria-label', input.placeholder);
  host.appendChild(root);
  let busy = false;

  const paint = (s: ProviderState): void => {
    const p = s.providers.list.find((x) => x.id === s.providers.active);
    setHidden(off, s.assistant.enabled);
    setHidden(form, !s.assistant.enabled);
    setText(now, s.assistant.enabled && p ? `${p.name}${p.model ? `, ${p.model}` : ''}` : '');
  };
  const line = (who: 'you' | 'model' | 'error', text: string): void => {
    const row = el(`<p class="ff-ma-line is-${who}"></p>`);
    setText(row, text);
    log.appendChild(row);
    log.scrollTop = log.scrollHeight;
  };

  q(off, 'button').addEventListener('click', openProviders);
  document.addEventListener(PROVIDERS_EVENT, (e) => paint((e as CustomEvent<ProviderState>).detail));
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    const question = input.value.trim();
    if (!question || busy) return;
    busy = true;
    setDisabled(send, true);
    input.value = '';
    line('you', question);
    void askAssistant(question).then(
      (r) => {
        const ran = r.steps.filter((s) => s.tool === 'run_command').map((s) => `${s.command}${s.ok ? '' : ' (!)'}`);
        line('model', `${r.text || t('Done')}${ran.length ? `\n${ran.join(', ')}` : ''}`);
      },
      (err) => line('error', err instanceof Error ? err.message : String(err)),
    ).finally(() => { busy = false; setDisabled(send, false); input.focus(); });
  });
  void loadProviders().then(paint, (err) => setText(now, err instanceof Error ? err.message : String(err)));
}
