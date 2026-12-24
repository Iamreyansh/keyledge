// Pictures for the interface.
use base64::Engine;

pub fn data_url(kind: &str, b: &[u8]) -> String { format!("data:image/{kind};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)) }
pub fn png(px: &[u8], w: usize, h: usize) -> Result<String, String> {
    let mut out = Vec::new();
    { let mut enc = png::Encoder::new(&mut out, w as u32, h as u32); enc.set_color(png::ColorType::Rgba); enc.set_depth(png::BitDepth::Eight);
      enc.write_header().and_then(|mut x| x.write_image_data(px)).map_err(|x| x.to_string())?; }
    Ok(data_url("png", &out))
}

/// App icons come with very different empty borders. Cut those off, then give every icon the same visual weight:
/// a full square plate looks bigger than a circle or a loose shape, so it gets a little more room around it.
pub fn balance(px: Vec<u8>, w: usize, h: usize) -> (usize, usize, Vec<u8>) {
    let (mut l, mut t, mut r, mut b, mut solid) = (w, h, 0, 0, 0usize);
    for y in 0..h { for x in 0..w { if px[(y * w + x) * 4 + 3] > 40 { l = l.min(x); t = t.min(y); r = r.max(x + 1); b = b.max(y + 1); solid += 1; } } }
    if r <= l || b <= t { return (w, h, px); }
    let (bw, bh) = (r - l, b - t);
    let side = bw.max(bh);
    let fill = solid as f64 / (side * side) as f64;
    let size = (side as f64 / (0.66 / fill).sqrt().clamp(0.84, 1.0)).round() as usize;
    let (ox, oy) = ((size - bw) / 2, (size - bh) / 2);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..bh { let (a, z) = (((y + t) * w + l) * 4, ((y + oy) * size + ox) * 4); out[z..z + bw * 4].copy_from_slice(&px[a..a + bw * 4]); }
    (size, size, out)
}
