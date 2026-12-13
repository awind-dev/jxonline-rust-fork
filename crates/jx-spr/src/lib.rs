//! SPR: 32-byte header, RGB palette, (offset,len) table, RLE frames.
//! Frame = u16 w,h, i16 offx,offy then runs of (count, alpha); alpha 0 = skip,
//! otherwise `count` palette indices follow. Each frame is decoded tightly into
//! its own `width * height` RGBA buffer (for FRAME_DRAW / RU_T_IMAGE_4), keeping
//! `offset_x`/`offset_y` so callers that need full-canvas placement can apply it.

pub struct SprFrame {
    pub width: u16,
    pub height: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    /// Tight RGBA8 pixels: `width as usize * height as usize * 4` bytes.
    pub rgba: Vec<u8>,
}

pub struct Spr {
    pub width: u16,
    pub height: u16,
    pub center_x: i16,
    pub center_y: i16,
    pub directions: u16,
    pub interval: u16,
    pub frames: Vec<SprFrame>,
}

fn u16_at(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?))
}
fn i16_at(d: &[u8], p: usize) -> Option<i16> {
    Some(i16::from_le_bytes(d.get(p..p + 2)?.try_into().ok()?))
}
fn u32_at(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(p..p + 4)?.try_into().ok()?))
}

impl Spr {
    pub fn frame(&self, index: usize) -> Option<&SprFrame> {
        self.frames.get(index).or_else(|| self.frames.first())
    }

    /// Reference spot (`RUIMAGE_RENDER_FLAG_REF_SPOT`), matching KRepresentShell2.cpp.
    pub fn ref_spot(&self) -> (i32, i32) {
        if self.center_x != 0 || self.center_y != 0 {
            (self.center_x as i32, self.center_y as i32)
        } else if self.width > 160 {
            (160, 192)
        } else {
            (0, 0)
        }
    }

    /// Bottom-centre of the visible pixels of a frame in tight frame-local coords.
    pub fn foot(&self, frame: usize) -> (f32, f32) {
        let Some(f) = self.frame(frame) else {
            return (0.0, 0.0);
        };
        let (w, h) = (f.width as usize, f.height as usize);
        if w == 0 || h == 0 {
            return (0.0, 0.0);
        }
        let (mut x0, mut x1, mut y1) = (w, 0usize, 0usize);
        for y in 0..h {
            for x in 0..w {
                if f.rgba[(y * w + x) * 4 + 3] != 0 {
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
    let width = g(4)?;
    let height = g(6)?;
    let center_x = i16_at(d, 8).ok_or("truncated header")?;
    let center_y = i16_at(d, 10).ok_or("truncated header")?;
    let nframes = g(12)? as usize;
    let ncolors = g(14)? as usize;
    let directions = g(16)?;
    let interval = g(18)?;
    let pal = d.get(32..32 + ncolors * 3).ok_or("truncated palette")?;
    let table = 32 + ncolors * 3;
    let base = table + nframes * 8;
    let mut frames = Vec::with_capacity(nframes);
    for f in 0..nframes {
        let off = u32_at(d, table + f * 8).ok_or("truncated table")? as usize;
        let len = u32_at(d, table + f * 8 + 4).ok_or("truncated table")? as usize;
        let mut frame = SprFrame {
            width: 0,
            height: 0,
            offset_x: 0,
            offset_y: 0,
            rgba: Vec::new(),
        };
        if let Some(fd) = d.get(base + off..(base + off + len).min(d.len())) {
            if fd.len() >= 8 {
                let fw = u16_at(fd, 0).unwrap() as usize;
                let fh = u16_at(fd, 2).unwrap() as usize;
                let ox = i16_at(fd, 4).unwrap();
                let oy = i16_at(fd, 6).unwrap();
                let mut rgba = vec![0u8; fw * fh * 4];
                let mut q = 8;
                'rows: for y in 0..fh {
                    let mut x = 0;
                    while x < fw {
                        let (Some(&n), Some(&a)) = (fd.get(q), fd.get(q + 1)) else {
                            break 'rows;
                        };
                        q += 2;
                        let n = n as usize;
                        if a == 0 {
                            x += n;
                            continue;
                        }
                        for _ in 0..n {
                            let Some(&c) = fd.get(q) else { break 'rows };
                            q += 1;
                            if x < fw && (c as usize) < ncolors {
                                let o = (y * fw + x) * 4;
                                rgba[o..o + 4].copy_from_slice(&[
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
                frame = SprFrame {
                    width: fw as u16,
                    height: fh as u16,
                    offset_x: ox,
                    offset_y: oy,
                    rgba,
                };
            }
        }
        frames.push(frame);
    }
    Ok(Spr {
        width,
        height,
        center_x,
        center_y,
        directions,
        interval,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_tight_frame_with_offsets() {
        let mut d = Vec::new();
        d.extend_from_slice(b"SPR\0");
        d.extend_from_slice(&100u16.to_le_bytes()); // width
        d.extend_from_slice(&80u16.to_le_bytes()); // height
        d.extend_from_slice(&50i16.to_le_bytes()); // center_x
        d.extend_from_slice(&60i16.to_le_bytes()); // center_y
        d.extend_from_slice(&1u16.to_le_bytes()); // nframes
        d.extend_from_slice(&2u16.to_le_bytes()); // ncolors
        d.extend_from_slice(&1u16.to_le_bytes()); // directions
        d.extend_from_slice(&100u16.to_le_bytes()); // interval
        d.resize(32, 0);
        // 2 RGB palette entries
        d.extend_from_slice(&[10, 20, 30, 40, 50, 60]);
        // frame body: 2x1 at offset (15, 25): skip 1, draw 1 index 1 alpha 255
        let mut fb = Vec::new();
        fb.extend_from_slice(&2u16.to_le_bytes());
        fb.extend_from_slice(&1u16.to_le_bytes());
        fb.extend_from_slice(&15i16.to_le_bytes());
        fb.extend_from_slice(&25i16.to_le_bytes());
        fb.extend_from_slice(&[1, 0, 1, 255, 1]);
        // offset table
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&(fb.len() as u32).to_le_bytes());
        d.extend_from_slice(&fb);

        let spr = decode(&d).unwrap();
        assert_eq!((spr.width, spr.height), (100, 80));
        assert_eq!(spr.directions, 1);
        assert_eq!(spr.ref_spot(), (50, 60));
        let f = spr.frame(0).unwrap();
        assert_eq!((f.width, f.height, f.offset_x, f.offset_y), (2, 1, 15, 25));
        assert_eq!(f.rgba, vec![0, 0, 0, 0, 40, 50, 60, 255]);
        assert_eq!(spr.foot(0), (1.5, 1.0));
    }
}
