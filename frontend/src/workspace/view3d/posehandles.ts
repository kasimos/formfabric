import { call } from '../../engine/service';
import { onPoseMode, poseMode } from '../body/posemode';
import type { Frame } from './frame';

type V3 = [number, number, number];

interface JointJson { index: number; parent: number | null; posed_position: V3 }
interface HandleJson { handle: string; joint: string; index: number; posed_position: V3 }
interface JointsReply { joints: JointJson[]; handles?: HandleJson[] }

const HIT_PX = 14;
const RING_PX = 7;

export class PoseHandles {
  hot = -1;
  private joints: JointJson[] = [];
  private handles: HandleJson[] = [];
  private drag: { i: number; p: V3; n: V3 } | null = null;
  private pending: V3 | null = null;
  private flight: Promise<void> | null = null;
  private pulling = false;
  private again = false;
  private readonly a = new Float64Array(3);
  private readonly b = new Float64Array(3);
  private readonly ro = new Float64Array(3);
  private readonly rd = new Float64Array(3);

  constructor(private readonly redraw: () => void) {
    onPoseMode(() => { void this.pull(); });
  }

  get active(): boolean {
    return poseMode.on && poseMode.body !== null && this.handles.length > 0;
  }

  get dragging(): boolean {
    return this.drag !== null;
  }

  docChanged(): void {
    if (poseMode.on && !this.drag) void this.pull();
  }

  private take(r: JointsReply): void {
    this.joints = r.joints;
    this.handles = r.handles ?? [];
  }

  private async pull(): Promise<void> {
    if (!poseMode.on || poseMode.body === null) {
      if (this.joints.length || this.handles.length) {
        this.joints = [];
        this.handles = [];
        this.hot = -1;
        this.redraw();
      }
      return;
    }
    if (this.pulling) {
      this.again = true;
      return;
    }
    this.pulling = true;
    do {
      this.again = false;
      try {
        this.take(await call<JointsReply>('body.joints', { id: poseMode.body }));
      } catch {
        this.joints = [];
        this.handles = [];
      }
    } while (this.again);
    this.pulling = false;
    this.redraw();
  }

  draw(ctx: CanvasRenderingContext2D, f: Frame, dpr: number, accent: string, ring: string): void {
    if (!this.active) return;
    const a = this.a;
    const b = this.b;
    ctx.save();
    ctx.lineCap = 'round';
    ctx.strokeStyle = ring;
    ctx.globalAlpha = 0.6;
    ctx.lineWidth = 1.5 * dpr;
    ctx.beginPath();
    for (const j of this.joints) {
      if (j.parent === null) continue;
      const p = this.joints[j.parent];
      if (!p) continue;
      if (!f.project(j.posed_position[0], j.posed_position[1], j.posed_position[2], a)) continue;
      if (!f.project(p.posed_position[0], p.posed_position[1], p.posed_position[2], b)) continue;
      ctx.moveTo(a[0] * dpr, a[1] * dpr);
      ctx.lineTo(b[0] * dpr, b[1] * dpr);
    }
    ctx.stroke();
    ctx.globalAlpha = 1;
    const live = this.drag ? this.drag.i : this.hot;
    this.handles.forEach((h, i) => {
      if (!f.project(h.posed_position[0], h.posed_position[1], h.posed_position[2], a)) return;
      const on = i === live;
      ctx.beginPath();
      ctx.arc(a[0] * dpr, a[1] * dpr, (on ? RING_PX + 2 : RING_PX) * dpr, 0, Math.PI * 2);
      ctx.fillStyle = accent;
      ctx.globalAlpha = on ? 0.9 : 0.35;
      ctx.fill();
      ctx.globalAlpha = 1;
      ctx.lineWidth = 2 * dpr;
      ctx.strokeStyle = accent;
      ctx.stroke();
    });
    ctx.restore();
  }

  hit(f: Frame, x: number, y: number): number {
    if (!this.active) return -1;
    let best = HIT_PX;
    let found = -1;
    this.handles.forEach((h, i) => {
      if (!f.project(h.posed_position[0], h.posed_position[1], h.posed_position[2], this.a)) return;
      const d = Math.hypot(this.a[0] - x, this.a[1] - y);
      if (d < best) {
        best = d;
        found = i;
      }
    });
    return found;
  }

  begin(f: Frame, i: number): void {
    const h = this.handles[i];
    if (!h) return;
    this.drag = { i, p: [...h.posed_position] as V3, n: [f.fwd[0], f.fwd[1], f.fwd[2]] };
    this.hot = i;
    void call('pattern.begin_drag', { label: 'Pose' }).catch(() => undefined);
  }

  move(f: Frame, x: number, y: number): void {
    const d = this.drag;
    if (!d || !f.ray(x, y, this.ro, this.rd)) return;
    const n = d.n;
    const den = this.rd[0] * n[0] + this.rd[1] * n[1] + this.rd[2] * n[2];
    if (Math.abs(den) < 1e-9) return;
    const t = ((d.p[0] - this.ro[0]) * n[0] + (d.p[1] - this.ro[1]) * n[1] + (d.p[2] - this.ro[2]) * n[2]) / den;
    if (!(t > 0)) return;
    this.pending = [this.ro[0] + this.rd[0] * t, this.ro[1] + this.rd[1] * t, this.ro[2] + this.rd[2] * t];
    this.flight ??= this.pump().finally(() => { this.flight = null; });
  }

  private async pump(): Promise<void> {
    while (this.pending && this.drag && poseMode.body !== null) {
      const to = this.pending;
      this.pending = null;
      const handle = this.handles[this.drag.i]?.handle;
      if (!handle) return;
      try {
        await call('body.pose', { id: poseMode.body, reach: [{ handle, to }] });
        this.take(await call<JointsReply>('body.joints', { id: poseMode.body }));
        this.redraw();
      } catch {
        return;
      }
    }
  }

  async end(): Promise<void> {
    if (!this.drag) return;
    await this.flight;
    if (this.pending) await this.pump();
    this.drag = null;
    this.pending = null;
    await call('pattern.end_drag', {}).catch(() => undefined);
    this.redraw();
  }
}
