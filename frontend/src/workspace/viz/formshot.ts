import { setClass, setDisabled, setText, setTitle } from '../../ui/dom';
import { t } from '../../ui/i18n';
import { hasCommand, missing, obj, quiet, run } from './api';
import type { VizHost } from './host';
import type { Pop } from './pop';

const SENSOR_MM = 36;

interface LinkStatus {
  available?: boolean;
  following?: boolean;
  syncs?: number;
  last_error?: string | null;
}

export class FormShot {
  private readonly send: HTMLButtonElement;
  private readonly keep: HTMLButtonElement;
  private readonly state: HTMLDivElement;
  private following = false;
  private busy = false;

  constructor(private readonly host: VizHost, private readonly pop: Pop) {
    pop.setLabel('FormShot');
    this.state = pop.note('FormShot is not running');
    pop.separator();
    this.send = pop.item('Send to FormShot', () => void this.push(false), 'upload');
    this.keep = pop.item('Keep in step', () => void this.toggle(), 'refresh');
    pop.onOpen = () => void this.refresh();
  }

  available(): void {
    const ok = hasCommand('formshot.send');
    setDisabled(this.send, !ok);
    setDisabled(this.keep, !ok);
    setTitle(this.pop.button, ok ? t('Render in FormShot, the photoreal renderer') : missing('formshot.send'));
  }

  private camera(): Record<string, unknown> {
    const cam = this.host.camera;
    const hfov = 2 * Math.atan(Math.tan(cam.fov / 2) * Math.max(cam.aspect, 0.1));
    return { position: cam.eye(), target: [...cam.target], focal_length_mm: SENSOR_MM / 2 / Math.tan(hfov / 2) };
  }

  private show(s: LinkStatus | undefined): void {
    this.following = s?.following === true;
    setClass(this.keep, 'is-on', this.following);
    this.pop.setActive(this.following);
    const english = !s?.available ? 'FormShot is not running' : this.following ? 'Keeping FormShot in step' : (s.syncs ?? 0) > 0 ? 'Sent to FormShot' : 'FormShot is ready';
    this.pop.text(this.state, english);
    setTitle(this.state, s?.last_error ?? '');
  }

  private async refresh(): Promise<void> {
    if (!hasCommand('formshot.status')) return;
    this.show(await quiet<LinkStatus>('formshot.status'));
  }

  private async push(follow: boolean): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    setDisabled(this.send, true);
    try {
      const r = await run<LinkStatus>('formshot.send', { follow, camera: this.camera() });
      if (r) this.show(obj(r) as LinkStatus);
      else await this.refresh();
    } finally {
      this.busy = false;
      setDisabled(this.send, !hasCommand('formshot.send'));
    }
  }

  private async toggle(): Promise<void> {
    if (this.following) {
      this.show(await run<LinkStatus>('formshot.stop'));
      return;
    }
    await this.push(true);
  }
}
