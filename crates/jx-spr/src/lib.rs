//! SPR: 32-byte header, RGB palette, (offset,len) table, RLE frames.
//! Frame = u16 w,h,offx,offy then runs of (count, alpha); alpha 0 = skip,
//! otherwise `count` palette indices follow.

pub struct Spr {
    pub width: u16,
    pub height: u16,
    pub frames: Vec<Vec<u8>>, // RGBA8, width*height each
}

fn u16_at(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?))
}
fn u32_at(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(p..p + 4)?.try_into().ok()?))
}

impl Spr {
    /// Bottom-centre of the visible pixels of a frame: where the feet are.
    pub fn foot(&self, frame: usize) -> (f32, f32) {
        let (w, h) = (self.width as usize, self.height as usize);
        let Some(f) = self.frames.get(frame) else { return (w as f32 / 2.0, h as f32) };
        let (mut x0, mut x1, mut y1) = (w, 0usize, 0usize);
        for y in 0..h {
            for x in 0..w {
                if f[(y * w + x) * 4 + 3] != 0 {
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y1 = y;
                }
            }
        }
        if x1 < x0 {
            return (w as f32 / 2.0, h as f32);
        }
        ((x0 + x1 + 1) as f32 / 2.0, (y1 + 1) as f32)
    }
}

pub fn decode(d: &[u8]) -> Result<Spr, String> {
    if d.get(0..3) != Some(b"SPR") {
        return Err("not an SPR file".into());
    }
    let g = |p| u16_at(d, p).ok_or("truncated header");
    let (w, h) = (g(4)? as usize, g(6)? as usize);
    let nframes = g(12)? as usize;
    let ncolors = g(14)? as usize;
    let pal = d.get(32..32 + ncolors * 3).ok_or("truncated palette")?;
    let table = 32 + ncolors * 3;
    let base = table + nframes * 8;
    let mut frames = Vec::new();
    for f in 0..nframes {
        let off = u32_at(d, table + f * 8).ok_or("truncated table")? as usize;
        let len = u32_at(d, table + f * 8 + 4).ok_or("truncated table")? as usize;
        let mut img = vec![0u8; w * h * 4];
        if let Some(fd) = d.get(base + off..(base + off + len).min(d.len())) {
            if fd.len() >= 8 {
                let fw = u16_at(fd, 0).unwrap() as usize;
                let fh = u16_at(fd, 2).unwrap() as usize;
                let ox = u16_at(fd, 4).unwrap() as usize;
                let oy = u16_at(fd, 6).unwrap() as usize;
                let mut q = 8;
                'rows: for y in 0..fh {
                    let mut x = 0;
                    while x < fw {
                        let (Some(&n), Some(&a)) = (fd.get(q), fd.get(q + 1)) else { break 'rows };
                        q += 2;
                        let n = n as usize;
                        if a == 0 {
                            x += n;
                            continue;
                        }
                        for _ in 0..n {
                            let Some(&c) = fd.get(q) else { break 'rows };
                            q += 1;
                            let (px, py) = (x + ox, y + oy);
                            if px < w && py < h && (c as usize) < ncolors {
                                let o = (py * w + px) * 4;
                                img[o..o + 4].copy_from_slice(&[
                                    pal[c as usize * 3],
                                    pal[c as usize * 3 + 1],
                                    pal[c as usize * 3 + 2],
                                    a,
                                ]);
                            }
                            x += 1;
                        }
                    }
                }
            }
        }
        frames.push(img);
    }
    Ok(Spr { width: w as u16, height: h as u16, frames })
}
