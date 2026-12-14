pub struct Image {
    width: usize,
    height: usize,
    channels: usize,
    data: Vec<u8>,
}

const MAX_PIXELS: usize = 1 << 26;

pub fn decode_png(bytes: &[u8]) -> Option<Image> {
    if !bytes.starts_with(b"\x89PNG") {
        return None;
    }
    let mut decoder = ::png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(::png::Transformations::EXPAND | ::png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = (reader.info().width as usize, reader.info().height as usize);
    if width == 0 || height == 0 || width.saturating_mul(height) > MAX_PIXELS {
        return None;
    }
    let mut data = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).ok()?;
    let channels = match info.color_type {
        ::png::ColorType::Grayscale => 1,
        ::png::ColorType::GrayscaleAlpha => 2,
        ::png::ColorType::Rgb => 3,
        ::png::ColorType::Rgba => 4,
        ::png::ColorType::Indexed => return None,
    };
    data.truncate(info.buffer_size());
    Some(Image { width, height, channels, data })
}

impl Image {
    fn texel(&self, x: usize, y: usize) -> [f32; 3] {
        let i = (y * self.width + x) * self.channels;
        match self.channels {
            1 | 2 => {
                let g = self.data[i] as f32;
                [g, g, g]
            }
            _ => [self.data[i] as f32, self.data[i + 1] as f32, self.data[i + 2] as f32],
        }
    }

    pub fn sample(&self, u: f32, v: f32) -> [f32; 3] {
        let fx = u.rem_euclid(1.0) * self.width as f32 - 0.5;
        let fy = v.rem_euclid(1.0) * self.height as f32 - 0.5;
        let x0 = fx.floor();
        let y0 = fy.floor();
        let (tx, ty) = (fx - x0, fy - y0);
        let wrap = |a: f32, n: usize| (a as isize).rem_euclid(n as isize) as usize;
        let (xa, xb) = (wrap(x0, self.width), wrap(x0 + 1.0, self.width));
        let (ya, yb) = (wrap(y0, self.height), wrap(y0 + 1.0, self.height));
        let (a, b, c, d) = (self.texel(xa, ya), self.texel(xb, ya), self.texel(xa, yb), self.texel(xb, yb));
        let mut out = [0.0; 3];
        for k in 0..3 {
            let top = a[k] + (b[k] - a[k]) * tx;
            let bottom = c[k] + (d[k] - c[k]) * tx;
            out[k] = top + (bottom - top) * ty;
        }
        out
    }
}

pub struct Paint {
    sum: Vec<[f32; 4]>,
}

impl Paint {
    pub fn new() -> Self {
        Paint { sum: Vec::new() }
    }

    pub fn grow(&mut self, n: usize) {
        self.sum.resize(n, [0.0; 4]);
    }

    pub fn add(&mut self, vertex: usize, rgb: [f32; 3]) {
        if let Some(s) = self.sum.get_mut(vertex) {
            s[0] += rgb[0];
            s[1] += rgb[1];
            s[2] += rgb[2];
            s[3] += 1.0;
        }
    }

    pub fn any(&self) -> bool {
        self.sum.iter().any(|s| s[3] > 0.0)
    }

    pub fn finish(self) -> Vec<[u8; 3]> {
        self.sum
            .into_iter()
            .map(|s| {
                if s[3] <= 0.0 {
                    return [200, 200, 200];
                }
                let c = |x: f32| (x / s[3]).round().clamp(0.0, 255.0) as u8;
                [c(s[0]), c(s[1]), c(s[2])]
            })
            .collect()
    }
}

pub fn linear_to_byte(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    s * 255.0
}
