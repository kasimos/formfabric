struct Params {
    n: u32,
    _a: u32,
    _b: u32,
    _c: u32,
}

@group(0) @binding(0) var<storage, read> W: array<f32>;
@group(0) @binding(1) var<storage, read> F: array<f32>;
@group(0) @binding(2) var<storage, read> ROW: array<u32>;
@group(0) @binding(3) var<storage, read> NB: array<u32>;
@group(0) @binding(4) var<storage, read_write> S: array<f32>;
@group(0) @binding(5) var<storage, read_write> DIR: array<f32>;
@group(0) @binding(6) var<storage, read_write> POOL: array<f32>;
@group(0) @binding(7) var<uniform> P: Params;

fn silu(x: f32) -> f32 {
    return x / (1.0 + exp(-x));
}

fn erf_nr(x: f32) -> f32 {
    let z = abs(x);
    let t = 1.0 / (1.0 + 0.5 * z);
    let poly = -z * z - 1.26551223 + t * (1.00002368 + t * (0.37409196 + t * (0.09678418 + t * (-0.18628806 + t * (0.27886807 + t * (-1.13520398 + t * (1.48851587 + t * (-0.82215223 + t * 0.17087277))))))));
    let r = 1.0 - t * exp(poly);
    return select(-r, r, x >= 0.0);
}

fn gelu(x: f32) -> f32 {
    return 0.5 * x * (1.0 + erf_nr(x * 0.70710678118654752));
}

fn layer_norm(x: ptr<function, array<f32, 96>>, g: u32, b: u32) {
    var mean = 0.0;
    for (var k = 0u; k < 96u; k++) { mean += (*x)[k]; }
    mean = mean / 96.0;
    var v = 0.0;
    for (var k = 0u; k < 96u; k++) { let d = (*x)[k] - mean; v += d * d; }
    let inv = 1.0 / sqrt(v / 96.0 + 1e-5);
    for (var k = 0u; k < 96u; k++) { (*x)[k] = ((*x)[k] - mean) * inv * W[g + k] + W[b + k]; }
}

@compute @workgroup_size(64)
fn encode(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.n) { return; }
    var a: array<f32, 96>;
    for (var o = 0u; o < 96u; o++) { a[o] = W[B_E0 + o]; }
    for (var k = 0u; k < 9u; k++) {
        let x = F[i * 9u + k];
        for (var o = 0u; o < 96u; o++) { a[o] += x * W[W_E0 + k * 96u + o]; }
    }
    for (var o = 0u; o < 96u; o++) { a[o] = silu(a[o]); }
    var h: array<f32, 96>;
    for (var o = 0u; o < 96u; o++) { h[o] = W[B_E2 + o]; }
    for (var k = 0u; k < 96u; k++) {
        let x = a[k];
        for (var o = 0u; o < 96u; o++) { h[o] += x * W[W_E2 + k * 96u + o]; }
    }
    let base = i * 96u;
    for (var o = 0u; o < 96u; o++) { S[base + o] = h[o]; }
    layer_norm(&h, G_N1, B_N1);
    let n1 = P.n * 96u + base;
    for (var o = 0u; o < 96u; o++) { S[n1 + o] = h[o]; }
}

@compute @workgroup_size(64)
fn block(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x;
    if (i >= P.n) { return; }
    var m: array<f32, 96>;
    let lo = ROW[i];
    let hi = ROW[i + 1u];
    for (var j = lo; j < hi; j++) {
        let s = P.n * 96u + NB[j] * 96u;
        for (var o = 0u; o < 96u; o++) { m[o] += S[s + o]; }
    }
    let inv = 1.0 / f32(max(hi - lo, 1u));
    var h: array<f32, 96>;
    let base = i * 96u;
    for (var o = 0u; o < 96u; o++) { h[o] = W[B_P + o] + S[base + o]; }
    for (var k = 0u; k < 96u; k++) {
        let x = m[k] * inv;
        for (var o = 0u; o < 96u; o++) { h[o] += x * W[W_P + k * 96u + o]; }
    }
    var z = h;
    layer_norm(&z, G_N2, B_N2);
    var wide: array<f32, 384>;
    for (var o = 0u; o < 384u; o++) { wide[o] = W[B_M0 + o]; }
    for (var k = 0u; k < 96u; k++) {
        let x = z[k];
        for (var o = 0u; o < 384u; o++) { wide[o] += x * W[W_M0 + k * 384u + o]; }
    }
    for (var o = 0u; o < 384u; o++) { wide[o] = gelu(wide[o]); }
    for (var o = 0u; o < 96u; o++) { h[o] += W[B_M2 + o]; }
    for (var k = 0u; k < 384u; k++) {
        let x = wide[k];
        for (var o = 0u; o < 96u; o++) { h[o] += x * W[W_M2 + k * 96u + o]; }
    }
    layer_norm(&h, G_OUT, B_OUT);
    let out = 2u * P.n * 96u + base;
    for (var o = 0u; o < 96u; o++) { S[out + o] = h[o]; }
    var a: array<f32, 96>;
    for (var o = 0u; o < 96u; o++) { a[o] = W[B_D0 + o]; }
    for (var k = 0u; k < 96u; k++) {
        let x = h[k];
        for (var o = 0u; o < 96u; o++) { a[o] += x * W[W_D0 + k * 96u + o]; }
    }
    for (var o = 0u; o < 96u; o++) { a[o] = silu(a[o]); }
    for (var c = 0u; c < 3u; c++) {
        var d = W[B_D2 + c];
        for (var k = 0u; k < 96u; k++) { d += a[k] * W[W_D2 + k * 3u + c]; }
        DIR[i * 3u + c] = tanh(d);
    }
}

@compute @workgroup_size(96)
fn pool(@builtin(local_invocation_id) lid: vec3<u32>) {
    let c = lid.x;
    var s = 0.0;
    let out = 2u * P.n * 96u;
    for (var v = 0u; v < P.n; v++) { s += S[out + v * 96u + c]; }
    POOL[c] = s / f32(max(P.n, 1u));
}
