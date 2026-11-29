//! Glyph rasterisation into one alpha atlas, at the physical pixel size actually drawn.
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontWeight {
    Regular,
    Semibold,
}

#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    /// Atlas position in pixels.
    pub ax: u16,
    pub ay: u16,
    pub w: u16,
    pub h: u16,
    /// Offset from pen position / baseline to the bitmap's top-left, in physical pixels.
    pub left: f32,
    pub top: f32,
    pub advance: f32,
}

pub const ATLAS: usize = 1024;

pub struct Fonts {
    regular: fontdue::Font,
    semibold: fontdue::Font,
    glyphs: HashMap<(FontWeight, char, u16), Glyph>,
    shelf_x: usize,
    shelf_y: usize,
    shelf_h: usize,
    /// Rasterised glyphs waiting for upload: (x, y, w, h, coverage).
    pub pending: Vec<(usize, usize, usize, usize, Vec<u8>)>,
    /// Set when the atlas was cleared; the renderer must flush queued text first.
    pub reset: bool,
}

impl Fonts {
    pub fn new(regular: &[u8], semibold: &[u8]) -> Result<Self, String> {
        let settings = fontdue::FontSettings::default();
        Ok(Self {
            regular: fontdue::Font::from_bytes(regular, settings).map_err(|e| e.to_string())?,
            semibold: fontdue::Font::from_bytes(semibold, settings).map_err(|e| e.to_string())?,
            glyphs: HashMap::new(),
            shelf_x: 1,
            shelf_y: 1,
            shelf_h: 0,
            pending: Vec::new(),
            reset: false,
        })
    }

    fn font(&self, weight: FontWeight) -> &fontdue::Font {
        match weight {
            FontWeight::Regular => &self.regular,
            FontWeight::Semibold => &self.semibold,
        }
    }

    pub fn ascent(&self, weight: FontWeight, px: f32) -> f32 {
        self.font(weight)
            .horizontal_line_metrics(px)
            .map_or(px * 0.8, |m| m.ascent)
    }

    pub fn kern(&self, weight: FontWeight, left: char, right: char, px: f32) -> f32 {
        self.font(weight)
            .horizontal_kern(left, right, px)
            .unwrap_or(0.)
    }

    pub fn advance(&self, weight: FontWeight, c: char, px: u16) -> f32 {
        self.font(weight).metrics(c, px as f32).advance_width
    }

    pub fn glyph(&mut self, weight: FontWeight, c: char, px: u16) -> Glyph {
        if let Some(glyph) = self.glyphs.get(&(weight, c, px)) {
            return *glyph;
        }
        let (metrics, coverage) = self.font(weight).rasterize(c, px as f32);
        let (w, h) = (metrics.width, metrics.height);
        if self.shelf_x + w + 1 > ATLAS {
            self.shelf_x = 1;
            self.shelf_y += self.shelf_h + 1;
            self.shelf_h = 0;
        }
        if self.shelf_y + h + 1 > ATLAS {
            // Full: start again. Only glyphs on screen are re-rasterised.
            self.glyphs.clear();
            self.pending.clear();
            self.shelf_x = 1;
            self.shelf_y = 1;
            self.shelf_h = 0;
            self.reset = true;
        }
        let glyph = Glyph {
            ax: self.shelf_x as u16,
            ay: self.shelf_y as u16,
            w: w as u16,
            h: h as u16,
            left: metrics.xmin as f32,
            top: -(metrics.height as f32 + metrics.ymin as f32),
            advance: metrics.advance_width,
        };
        if w > 0 && h > 0 {
            self.pending
                .push((self.shelf_x, self.shelf_y, w, h, coverage));
        }
        self.shelf_x += w + 1;
        self.shelf_h = self.shelf_h.max(h);
        self.glyphs.insert((weight, c, px), glyph);
        glyph
    }

    /// Width in physical pixels.
    pub fn measure(&self, text: &str, weight: FontWeight, px: u16) -> f32 {
        let mut width = 0.;
        let mut previous = None;
        for c in text.chars() {
            if let Some(p) = previous {
                width += self.kern(weight, p, c, px as f32);
            }
            width += self.advance(weight, c, px);
            previous = Some(c);
        }
        width
    }
}
