import type { Frame } from './frame';

const FULL_VS = `#version 300 es
out vec2 vUv;
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
  vUv = p * 0.5 + 0.5;
  gl_Position = vec4(p, 0.0, 1.0);
}`;

const VIEWPOS = `
uniform sampler2D uDepth;
uniform vec4 uProj;
vec3 viewPos(vec2 uv) {
  float d = texture(uDepth, uv).r;
  float zn = d * 2.0 - 1.0;
  float vz = -uProj.w / (zn + uProj.z);
  vec2 ndc = uv * 2.0 - 1.0;
  return vec3(ndc.x * -vz / uProj.x, ndc.y * -vz / uProj.y, vz);
}`;

const AO_FS = `#version 300 es
precision highp float;
in vec2 vUv;
${VIEWPOS}
uniform vec2 uTexel;
uniform float uRadius;
uniform float uPxPerUnit;
out vec4 outAo;
const int N = 14;
void main() {
  float d = texture(uDepth, vUv).r;
  if (d >= 0.99999) { outAo = vec4(1.0); return; }
  vec3 P = viewPos(vUv);
  vec3 Px = viewPos(vUv + vec2(uTexel.x, 0.0)) - P;
  vec3 Py = viewPos(vUv + vec2(0.0, uTexel.y)) - P;
  vec3 Nn = normalize(cross(Px, Py));
  if (dot(Nn, -P) < 0.0) Nn = -Nn;
  float rpx = uRadius * uPxPerUnit / max(-P.z, 1e-4);
  if (rpx < 1.0) { outAo = vec4(1.0); return; }
  rpx = min(rpx, 90.0);
  float spin = fract(sin(dot(floor(gl_FragCoord.xy), vec2(12.9898, 78.233))) * 43758.5453) * 6.2831853;
  float sum = 0.0;
  float r2 = uRadius * uRadius;
  for (int i = 0; i < N; i++) {
    float a = (float(i) + 0.5) / float(N);
    float ang = a * 6.2831853 * 2.618 + spin;
    vec2 off = vec2(cos(ang), sin(ang)) * a * rpx * uTexel;
    vec3 Q = viewPos(vUv + off);
    vec3 v = Q - P;
    float vv = dot(v, v);
    float f = max(r2 - vv, 0.0) / r2;
    sum += f * f * f * max(dot(v, Nn) - 0.01 * uRadius, 0.0) / (vv + 0.01 * r2);
  }
  float ao = max(0.0, 1.0 - 2.6 * sum / float(N));
  outAo = vec4(ao, ao, ao, 1.0);
}`;

const BLUR_FS = `#version 300 es
precision highp float;
in vec2 vUv;
${VIEWPOS}
uniform sampler2D uAo;
uniform vec2 uDir;
out vec4 outAo;
void main() {
  float z0 = viewPos(vUv).z;
  float sum = 0.0;
  float wsum = 0.0;
  for (int i = -4; i <= 4; i++) {
    vec2 uv = vUv + uDir * float(i);
    float z = viewPos(uv).z;
    float w = exp(-float(i * i) / 10.0) * exp(-abs(z - z0) / max(abs(z0) * 0.02, 1e-3));
    sum += texture(uAo, uv).r * w;
    wsum += w;
  }
  float ao = sum / max(wsum, 1e-5);
  outAo = vec4(ao, ao, ao, 1.0);
}`;

const COMP_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uColor;
uniform sampler2D uAo;
uniform float uStrength;
out vec4 outColor;
void main() {
  vec4 c = texture(uColor, vUv);
  float ao = texture(uAo, vUv).r;
  outColor = vec4(c.rgb * mix(1.0, ao, uStrength), c.a);
}`;

function compile(gl: WebGL2RenderingContext, type: number, src: string): WebGLShader {
  const sh = gl.createShader(type) as WebGLShader;
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh) ?? 'shader');
  return sh;
}

function link(gl: WebGL2RenderingContext, fs: string): WebGLProgram {
  const p = gl.createProgram() as WebGLProgram;
  gl.attachShader(p, compile(gl, gl.VERTEX_SHADER, FULL_VS));
  gl.attachShader(p, compile(gl, gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'link');
  return p;
}

interface Target {
  fbo: WebGLFramebuffer | null;
  tex: WebGLTexture | null;
}

/**
 * Screen-space ambient occlusion behind the 3D View: the world is drawn into a multisampled
 * buffer, resolved, occluded at half resolution from the depth alone, blurred with a depth-aware
 * filter and composited onto the canvas in one pass, so the canvas still shows one finished frame.
 */
export class Post {
  private readonly ao: WebGLProgram;
  private readonly blur: WebGLProgram;
  private readonly comp: WebGLProgram;
  private readonly vao: WebGLVertexArrayObject | null;
  private msFbo: WebGLFramebuffer | null = null;
  private msColor: WebGLRenderbuffer | null = null;
  private msDepth: WebGLRenderbuffer | null = null;
  private color: Target = { fbo: null, tex: null };
  private depthFbo: WebGLFramebuffer | null = null;
  private depthTex: WebGLTexture | null = null;
  private aoA: Target = { fbo: null, tex: null };
  private aoB: Target = { fbo: null, tex: null };
  private w = 0;
  private h = 0;
  private samples = 1;
  strength = 0.75;
  radius = 90;

  constructor(private readonly gl: WebGL2RenderingContext) {
    this.ao = link(gl, AO_FS);
    this.blur = link(gl, BLUR_FS);
    this.comp = link(gl, COMP_FS);
    this.vao = gl.createVertexArray();
    this.samples = Math.max(1, Math.min(4, gl.getParameter(gl.MAX_SAMPLES) as number));
  }

  private texture(w: number, h: number, internal: number, format: number, type: number, filter: number): WebGLTexture | null {
    const gl = this.gl;
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, internal, w, h, 0, format, type, null);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return t;
  }

  private target(w: number, h: number): Target {
    const gl = this.gl;
    const tex = this.texture(w, h, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, gl.LINEAR);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { fbo, tex };
  }

  private free(): void {
    const gl = this.gl;
    for (const t of [this.color, this.aoA, this.aoB]) {
      gl.deleteFramebuffer(t.fbo);
      gl.deleteTexture(t.tex);
    }
    gl.deleteFramebuffer(this.msFbo);
    gl.deleteRenderbuffer(this.msColor);
    gl.deleteRenderbuffer(this.msDepth);
    gl.deleteFramebuffer(this.depthFbo);
    gl.deleteTexture(this.depthTex);
  }

  private ensure(w: number, h: number): void {
    if (w === this.w && h === this.h && this.msFbo) return;
    const gl = this.gl;
    this.free();
    this.w = w;
    this.h = h;
    this.msColor = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.msColor);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, this.samples, gl.RGBA8, w, h);
    this.msDepth = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.msDepth);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, this.samples, gl.DEPTH_COMPONENT24, w, h);
    this.msFbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.msFbo);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, this.msColor);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, this.msDepth);
    this.color = this.target(w, h);
    this.depthTex = this.texture(w, h, gl.DEPTH_COMPONENT24, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, gl.NEAREST);
    this.depthFbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.depthFbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.depthTex, 0);
    const hw = Math.max(1, w >> 1);
    const hh = Math.max(1, h >> 1);
    this.aoA = this.target(hw, hh);
    this.aoB = this.target(hw, hh);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindRenderbuffer(gl.RENDERBUFFER, null);
  }

  /** Points drawing at the offscreen buffer; the caller draws the world as usual, then calls finish. */
  begin(w: number, h: number): void {
    this.ensure(w, h);
    this.gl.bindFramebuffer(this.gl.FRAMEBUFFER, this.msFbo);
  }

  finish(f: Frame): void {
    const gl = this.gl;
    const { w, h } = this;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.msFbo);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.color.fbo);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.depthFbo);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.DEPTH_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, null);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.depthMask(false);
    gl.bindVertexArray(this.vao);
    const hw = Math.max(1, w >> 1);
    const hh = Math.max(1, h >> 1);
    const p = f.proj;
    const proj = (prog: WebGLProgram): void => {
      gl.uniform4f(gl.getUniformLocation(prog, 'uProj'), p[0], p[5], p[10], p[14]);
      gl.uniform1i(gl.getUniformLocation(prog, 'uDepth'), 0);
    };
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.depthTex);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.aoA.fbo);
    gl.viewport(0, 0, hw, hh);
    gl.useProgram(this.ao);
    proj(this.ao);
    gl.uniform2f(gl.getUniformLocation(this.ao, 'uTexel'), 1 / w, 1 / h);
    gl.uniform1f(gl.getUniformLocation(this.ao, 'uRadius'), this.radius);
    gl.uniform1f(gl.getUniformLocation(this.ao, 'uPxPerUnit'), p[5] * 0.5 * h);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.useProgram(this.blur);
    proj(this.blur);
    gl.uniform1i(gl.getUniformLocation(this.blur, 'uAo'), 1);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.aoB.fbo);
    gl.bindTexture(gl.TEXTURE_2D, this.aoA.tex);
    gl.uniform2f(gl.getUniformLocation(this.blur, 'uDir'), 1 / hw, 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.aoA.fbo);
    gl.bindTexture(gl.TEXTURE_2D, this.aoB.tex);
    gl.uniform2f(gl.getUniformLocation(this.blur, 'uDir'), 0, 1 / hh);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.useProgram(this.comp);
    gl.uniform1i(gl.getUniformLocation(this.comp, 'uColor'), 0);
    gl.uniform1i(gl.getUniformLocation(this.comp, 'uAo'), 1);
    gl.uniform1f(gl.getUniformLocation(this.comp, 'uStrength'), this.strength);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.color.tex);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.aoA.tex);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindVertexArray(null);
    gl.depthMask(true);
  }
}
