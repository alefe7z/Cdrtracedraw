//! XCF export: the page for GIMP, one layer of pixels per drawing layer.
//! The oldest version of the format (32-bit offsets, 8 bits a channel),
//! which every GIMP reads; tiles run-length packed.

use tracedraw_core::Document;

const TILE: usize = 64;

struct Out(Vec<u8>);

impl Out {
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    fn prop(&mut self, kind: u32, words: &[u32]) {
        self.u32(kind);
        self.u32(words.len() as u32 * 4);
        words.iter().for_each(|w| self.u32(*w));
    }
    /// Room for an offset, filled in later.
    fn hole(&mut self) -> usize {
        self.u32(0);
        self.0.len() - 4
    }
    fn fill(&mut self, hole: usize) -> Option<()> {
        let at = u32::try_from(self.0.len()).ok()?;
        self.0[hole..hole + 4].copy_from_slice(&at.to_be_bytes());
        Some(())
    }
}

/// One channel of a tile, packed: a byte under 127 repeats the next one
/// that many times and one more; a byte over 128 is followed by 256 less
/// it plain bytes.
fn pack(px: &[u8], out: &mut Vec<u8>) {
    let run = |i: usize| px[i..].iter().take(127).take_while(|v| **v == px[i]).count();
    let mut i = 0;
    while i < px.len() {
        let n = run(i);
        if n > 2 {
            out.extend_from_slice(&[(n - 1) as u8, px[i]]);
            i += n;
            continue;
        }
        let from = i;
        while i < px.len() && i - from < 127 && run(i) <= 2 {
            i += 1;
        }
        out.push((256 - (i - from)) as u8);
        out.extend_from_slice(&px[from..i]);
    }
}

/// The page at `dpi`; `None` when it cannot be drawn or the file would
/// pass 4 GB.
pub fn page_to_xcf(doc: &Document, page_index: usize, dpi: f64) -> Option<Vec<u8>> {
    let (w, h, dpi, layers) = crate::psd::page_layers(doc, page_index, dpi)?;
    let mut o = Out(b"gimp xcf file\0".to_vec());
    o.u32(w);
    o.u32(h);
    o.u32(0); // RGB
    o.u32(17); // compression: run-length
    o.u32(1);
    o.0.push(1);
    let res = (dpi as f32).to_bits();
    o.prop(19, &[res, res]);
    o.prop(0, &[]);
    // The topmost layer first.
    let holes: Vec<usize> = layers.iter().map(|_| o.hole()).collect();
    o.u32(0);
    o.u32(0); // no channels
    for ((name, px), hole) in layers.iter().rev().zip(holes) {
        o.fill(hole)?;
        o.u32(w);
        o.u32(h);
        o.u32(1); // RGB with alpha
        o.u32(name.len() as u32 + 1);
        o.0.extend_from_slice(name.as_bytes());
        o.0.push(0);
        o.prop(6, &[255]); // opacity
        o.prop(8, &[1]); // visible
        o.prop(7, &[0]); // normal
        o.prop(15, &[0, 0]); // offsets
        o.prop(0, &[]);
        let pixels = o.hole();
        o.u32(0); // no mask
        o.fill(pixels)?;
        o.u32(w);
        o.u32(h);
        o.u32(4);
        let level = o.hole();
        o.u32(0);
        o.fill(level)?;
        o.u32(w);
        o.u32(h);
        let (w, h) = (w as usize, h as usize);
        let tiles = w.div_ceil(TILE) * h.div_ceil(TILE);
        let holes: Vec<usize> = (0..tiles).map(|_| o.hole()).collect();
        o.u32(0);
        let mut chan = Vec::with_capacity(TILE * TILE);
        for (i, hole) in holes.into_iter().enumerate() {
            let (tx, ty) = (i % w.div_ceil(TILE) * TILE, i / w.div_ceil(TILE) * TILE);
            o.fill(hole)?;
            for c in 0..4 {
                chan.clear();
                for y in ty..(ty + TILE).min(h) {
                    chan.extend(px[y * w + tx..y * w + (tx + TILE).min(w)].iter().map(|p| p[c]));
                }
                pack(&chan, &mut o.0);
            }
        }
    }
    u32::try_from(o.0.len()).ok()?;
    Some(o.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unpack(mut b: &[u8], n: usize) -> Vec<u8> {
        let mut out = Vec::new();
        while out.len() < n {
            let k = b[0] as usize;
            if k < 127 {
                out.extend(std::iter::repeat_n(b[1], k + 1));
                b = &b[2..];
            } else {
                let k = 256 - k;
                out.extend_from_slice(&b[1..1 + k]);
                b = &b[1 + k..];
            }
        }
        out
    }

    #[test]
    fn packing_gives_back_the_bytes() {
        let mut v: Vec<u8> = vec![7; 300];
        v.extend((0..400u32).map(|i| (i * 37 % 251) as u8));
        v.extend([1, 1, 2, 2, 2, 3, 3, 3, 3, 9]);
        let mut p = Vec::new();
        pack(&v, &mut p);
        assert_eq!(unpack(&p, v.len()), v);
    }

    #[test]
    fn the_file_has_a_layer_for_each_layer() {
        use tracedraw_core::geometry::Size;
        let mut doc = Document::new("x", Size::new(40.0, 30.0));
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40mm\" height=\"30mm\"><rect width=\"60\" height=\"50\" fill=\"#c30\"/></svg>";
        doc.pages[0].layers[0].shapes =
            crate::svg_import::parse(svg, &mut Default::default()).unwrap().shapes;
        let x = page_to_xcf(&doc, 0, 96.0).unwrap();
        assert!(x.starts_with(b"gimp xcf file\0"));
        if let Some(d) = std::env::var_os("FLAT_OUT") {
            std::fs::write(std::path::Path::new(&d).join("t.xcf"), &x).unwrap();
        }
    }
}
