type Listener = () => void;

const listeners = new Set<Listener>();

export const poseMode: { on: boolean; body: number | null } = { on: false, body: null };

export function setPoseMode(on: boolean, body: number | null): void {
  if (poseMode.on === on && poseMode.body === body) return;
  poseMode.on = on;
  poseMode.body = body;
  for (const f of listeners) f();
}

export function onPoseMode(f: Listener): () => void {
  listeners.add(f);
  return () => listeners.delete(f);
}
