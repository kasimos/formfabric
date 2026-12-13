import { serviceUrl } from './service';

export interface ModelDownload {
  state: 'idle' | 'running' | 'done' | 'failed';
  done: number;
  total: number;
  error: string | null;
}

export interface ModelInfo {
  id: string;
  title: string;
  license: string;
  source: string;
  used_by: string;
  note: string;
  bytes: number;
  sha256: string;
  present: boolean;
  damaged: boolean;
  download: ModelDownload;
}

export interface ModelsReply {
  models: ModelInfo[];
  folder: string;
}

async function send(path: string, init?: RequestInit): Promise<ModelsReply> {
  const response = await fetch(serviceUrl(path), { cache: 'no-store', ...init });
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(String((body as { detail?: string }).detail ?? response.statusText));
  return body as ModelsReply;
}

export function fetchModels(): Promise<ModelsReply> {
  return send('/api/models');
}

export function downloadModel(url?: string): Promise<ModelsReply> {
  return send('/api/models/nedo/download', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(url ? { url } : {}) });
}

export function importModel(file: Blob): Promise<ModelsReply> {
  return send('/api/models/nedo/import', { method: 'POST', body: file });
}

export function removeModel(): Promise<ModelsReply> {
  return send('/api/models/nedo', { method: 'DELETE' });
}
